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
        let binary = LspSettings::for_worktree(Self::LANGUAGE_SERVER_ID, worktree)
            .ok()
            .and_then(|s| s.binary);
        let (path, arguments, env) = match binary {
            Some(binary) => (binary.path, binary.arguments, binary.env),
            None => (None, None, None),
        };
        // Start from the worktree's shell environment so the server can find tools such
        // as `npx`, `mops`, and `dfx` on the project's PATH (including direnv setups).
        // Variables from the settings take precedence.
        let mut shell_env = worktree.shell_env();
        let settings_env: Vec<(String, String)> = env.into_iter().flatten().collect();
        shell_env.retain(|(key, _)| !settings_env.iter().any(|(k, _)| k == key));
        shell_env.extend(settings_env);
        let env = shell_env;

        // A user-specified binary takes precedence over the downloaded server.
        if let Some(path) = path {
            return Ok(zed::Command {
                command: path,
                args: arguments.unwrap_or_else(|| vec!["--stdio".to_string()]),
                env,
            });
        }

        let server_path = self.server_script_path(language_server_id)?;
        let current_dir =
            env::current_dir().map_err(|e| format!("failed to get current directory: {e}"))?;
        let script = current_dir.join(&server_path).to_string_lossy().to_string();

        let mut args = vec![script];
        args.extend(arguments.unwrap_or_else(|| vec!["--stdio".to_string()]));

        Ok(zed::Command {
            command: zed::node_binary_path()?,
            args,
            env,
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

        match Self::install_server(language_server_id) {
            Ok(server_path) => {
                zed::set_language_server_installation_status(
                    language_server_id,
                    &zed::LanguageServerInstallationStatus::None,
                );
                self.cached_script_path = Some(server_path.clone());
                Ok(server_path)
            }
            Err(e) => {
                zed::set_language_server_installation_status(
                    language_server_id,
                    &zed::LanguageServerInstallationStatus::Failed(e.clone()),
                );
                Err(e)
            }
        }
    }

    /// Ensures the latest server is installed and returns its script path.
    /// Falls back to an already installed server if the latest release cannot be fetched.
    fn install_server(language_server_id: &LanguageServerId) -> Result<String> {
        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let release = match zed::latest_github_release(
            GITHUB_REPOSITORY,
            zed::GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        ) {
            Ok(release) => release,
            Err(e) => {
                return Self::find_installed_server().ok_or_else(|| {
                    format!("failed to fetch the latest release of {GITHUB_REPOSITORY}: {e}")
                });
            }
        };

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

            if let Err(e) = zed::download_file(
                &download_url,
                &latest_package_name,
                zed::DownloadedFileType::Zip,
            ) {
                return Self::find_installed_server()
                    .ok_or_else(|| format!("failed to download {download_url}: {e}"));
            }

            if !Self::server_exists(&server_path) {
                return Err(format!(
                    "downloaded package does not contain the server script: {server_path}"
                ));
            }

            // Cleanup is best-effort; a failure here should not prevent the server from starting.
            if let Err(e) = Self::clean_old_packages(&latest_package_name) {
                eprintln!("failed to clean old packages: {e}");
            }
        }

        Ok(server_path)
    }

    /// Returns the script path of the newest installed package, if any.
    fn find_installed_server() -> Option<String> {
        fs::read_dir(".")
            .ok()?
            .filter_map(std::result::Result::ok)
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().to_string();
                let version = parse_version(name.strip_prefix(&format!("{PACKAGE_NAME}-"))?)?;
                let server_path = format!("{name}/{SERVER_PATH}");
                Self::server_exists(&server_path).then_some((version, server_path))
            })
            .max_by(|(a, _), (b, _)| a.cmp(b))
            .map(|(_, server_path)| server_path)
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

/// Parses a version string like `1.2.3` into comparable numeric components.
fn parse_version(version: &str) -> Option<Vec<u64>> {
    version.split('.').map(|part| part.parse().ok()).collect()
}
