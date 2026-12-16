use std::{env, fs};
use zed_extension_api::{
    self as zed, CodeLabel, Command, LanguageServerId, Result, Worktree,
    lsp::{Completion, Symbol},
    serde_json::Value,
    settings::LspSettings,
};

mod language_servers;

use crate::language_servers::{Motoko, label_for_completion, label_for_symbol};

/// Main extension for Motoko support in Zed
struct MotokoExtension {
    motoko: Option<Motoko>,
}

impl zed::Extension for MotokoExtension {
    fn new() -> Self {
        Self { motoko: None }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> zed::Result<Command> {
        match language_server_id.as_ref() {
            Motoko::LANGUAGE_SERVER_ID => {
                let motoko = self.motoko.get_or_insert_with(Motoko::new);
                motoko.language_server_command(language_server_id, worktree)
            }
            language_server_id => Err(format!("unknown language server: {language_server_id}")),
        }
    }

    fn language_server_workspace_configuration(
        &mut self,
        server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> zed::Result<Option<Value>> {
        match server_id.as_ref() {
            Motoko::LANGUAGE_SERVER_ID => Motoko::language_server_workspace_configuration(worktree),
            _ => Ok(None),
        }
    }

    fn language_server_initialization_options(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> zed::Result<Option<Value>> {
        match language_server_id.as_ref() {
            Motoko::LANGUAGE_SERVER_ID => Motoko::language_server_initialization_options(worktree),
            language_server_id => Err(format!("unknown language server: {language_server_id}")),
        }
    }

    fn label_for_completion(
        &self,
        language_server_id: &LanguageServerId,
        completion: Completion,
    ) -> Option<CodeLabel> {
        match language_server_id.as_ref() {
            Motoko::LANGUAGE_SERVER_ID => label_for_completion(&completion),
            _ => None,
        }
    }

    fn label_for_symbol(
        &self,
        language_server_id: &LanguageServerId,
        symbol: Symbol,
    ) -> Option<CodeLabel> {
        match language_server_id.as_ref() {
            Motoko::LANGUAGE_SERVER_ID => label_for_symbol(&symbol),
            _ => None,
        }
    }
}

zed::register_extension!(MotokoExtension);
