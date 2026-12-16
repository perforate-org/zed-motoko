use crate::{Command, LanguageServerId, LspSettings, Result, Value, Worktree, env, fs, zed};

const SERVER_PATH: &str = "extension/out/server.js";
const PACKAGE_NAME: &str = "vscode-motoko";
const GITHUB_REPOSITORY: &str = "caffeinelabs/vscode-motoko";

#[derive(Default)]
pub struct Motoko {
    cached_script_path: Option<String>,
}

impl Motoko {
    pub const LANGUAGE_SERVER_ID: &'static str = "motoko-language-server";

    pub fn new() -> Self {
        Self::default()
    }

    /// Checks if the server script exists at the given path.
    fn server_exists(server_path: &str) -> bool {
        fs::metadata(server_path).is_ok_and(|stat| stat.is_file())
    }

    pub fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> zed::Result<Command> {
        let server_path = self.server_script_path(language_server_id)?;

        let env = LspSettings::for_worktree(Self::LANGUAGE_SERVER_ID, worktree)
            .ok()
            .and_then(|s| s.binary)
            .and_then(|binary| binary.env);

        let current_dir =
            env::current_dir().map_err(|e| format!("failed to get current directory: {e}"))?;
        let script = current_dir.join(&server_path).to_string_lossy().to_string();

        Ok(zed::Command {
            command: zed::node_binary_path()?,
            args: vec![script, "--stdio".to_string()],
            env: env.into_iter().flatten().collect(),
        })
    }

    pub fn language_server_workspace_configuration(
        worktree: &Worktree,
    ) -> zed::Result<Option<Value>> {
        let settings = LspSettings::for_worktree(Self::LANGUAGE_SERVER_ID, worktree)
            .ok()
            .and_then(|lsp_settings| lsp_settings.settings);

        match settings {
            Some(settings) => Ok(Some(settings)),
            None => Ok(Self::language_server_initialization_options(worktree)?
                .and_then(|options| options.get(Self::LANGUAGE_SERVER_ID).cloned())),
        }
    }

    pub fn language_server_initialization_options(
        worktree: &Worktree,
    ) -> zed::Result<Option<Value>> {
        let options = LspSettings::for_worktree(Self::LANGUAGE_SERVER_ID, worktree)
            .map(|lsp_settings| lsp_settings.initialization_options)?;

        Ok(options)
    }

    /// Returns the path to the server script, downloading it if necessary.
    pub fn server_script_path(&mut self, language_server_id: &LanguageServerId) -> Result<String> {
        if let Some(path) = &self.cached_script_path
            && Self::server_exists(path)
        {
            return Ok(path.clone());
        }

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let release = zed::latest_github_release(
            GITHUB_REPOSITORY,
            zed::GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;

        // Strip 'v' prefix from release.version if present
        let release_version = release
            .version
            .strip_prefix('v')
            .unwrap_or(&release.version);

        let latest_package_name = format!("{PACKAGE_NAME}-{release_version}");
        let server_path = format!("{latest_package_name}/{SERVER_PATH}");

        if !Self::server_exists(&server_path) {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );

            let download_url = format!(
                "https://github.com/{GITHUB_REPOSITORY}/releases/download/v{release_version}/{latest_package_name}.vsix"
            );

            zed::download_file(
                &download_url,
                &latest_package_name,
                zed::DownloadedFileType::Zip,
            )
            .map_err(|e| format!("failed to download {download_url}: {e}"))?;

            // Clean up old packages after successful download
            Self::clean_old_packages(&latest_package_name)
                .map_err(|e| format!("failed to clean old packages: {e}"))?;
        }

        self.cached_script_path = Some(server_path.clone());
        Ok(server_path)
    }

    /// Removes old vscode-motoko packages but keeps the latest one.
    fn clean_old_packages(latest_package_name: &str) -> Result<()> {
        let entries = fs::read_dir(".").map_err(|e| format!("failed to read directory: {e}"))?;

        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(e) => {
                    eprintln!("failed to read directory entry: {e}");
                    continue;
                }
            };

            let path = entry.path();
            if !path.is_dir() {
                continue;
            }

            let dir_name = entry.file_name().to_string_lossy().to_string();

            // Only remove vscode-motoko package directories other than the latest one
            if dir_name.starts_with(PACKAGE_NAME)
                && dir_name != latest_package_name
                && let Err(e) = fs::remove_dir_all(&path)
            {
                eprintln!("failed to remove old package directory {dir_name}: {e}");
            }
        }

        Ok(())
    }
}
