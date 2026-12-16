# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

## 0.2.0 - 2026-12-16

### Added

- Run buttons next to `test(...)` and `suite(...)` calls from `mo:test`, which run `mops test` for the current file.
- Tasks to run the current file with `moc -r` (using the `moc` from the `mops.toml` toolchain, the one bundled with dfx, or `moc` on `PATH`) and type-check it with `mops check`.
- icp-cli tasks: `icp network start -d`, `icp deploy`, and `icp network stop`.
- Syntax-highlighted labels for completions (`name : Type`) and symbols (`module Name`, `class Name`, etc.).
- `lsp.motoko-language-server.binary.path` and `binary.arguments` settings to use a custom language server.
- Motoko snippets for actors, functions, `switch`, types, and `mo:test`.
- Candid text objects for services, record and variant types, methods, and comments.
- Block comment configuration for Motoko and Candid.
- Markdown highlighting in `///` doc comments (inline elements only).

### Changed

- icp-cli is now the primary deployment tool in tasks and documentation. dfx is still used by `dfx deploy --playground` and the `mo-dev` tasks.
- The language server is started with the worktree's shell environment, so it can find tools such as `npx`, `mops`, and `dfx` on the project's `PATH`. Variables in `binary.env` still take precedence.
- Updated tree-sitter-motoko.

### Fixed

- The language server now starts with an already installed version when the latest release cannot be fetched or downloaded (e.g., offline or rate limited).
- A failure to remove old language server packages no longer prevents the server from starting.
- Installation failures are reported in Zed's language server status.

## 0.1.1 - 2026-01-07

### Added

- Indentation for Candid.

### Changed

- Improved syntax highlighting, outline, indentation, and bracket matching for Motoko and Candid.
- The language server, `mo-dev`, and the formatter are now referenced from the `caffeinelabs` organization.
- Updated tree-sitter-motoko and tree-sitter-candid.

## 0.1.0 - 2025-11-24

### Added

- Candid language support (`.did`) with syntax highlighting, bracket matching, and outline.
- Motoko text objects, overrides, imports, and injections.
- Formatter configuration documentation.

### Changed

- Updated tree-sitter-motoko.

## 0.0.4 - 2025-11-05

### Added

- Outline for Motoko.
- Tasks for `dfx`, `mops`, and `mo-dev`.
- Language server settings: `binary.env`, `settings`, and `initialization_options`.
- Highlighting for type binding names, record properties, function patterns, comment text, and the `in`, `mixin`, and `weak` keywords.
- `#` as a word character, so tags are selected as a whole.

### Changed

- Updated to `zed_extension_api` 0.7 ([#1](https://github.com/perforate-org/zed-motoko/pull/1)).
- The language server is downloaded from the official `dfinity/vscode-motoko` releases.
- Licensed under either Apache-2.0 or MIT.

### Removed

- Windows path workaround that is no longer needed.

## 0.0.3 - 2025-06-09

### Added

- Highlighting for property access, tuple projection, and angle bracket operators.

### Changed

- Updated tree-sitter-motoko.
- Tidied up operator highlighting.

## 0.0.2 - 2025-06-02

### Added

- Highlighting for the `persistent` keyword and the `->` operator.
- Angle bracket support in the bracket configuration.

### Changed

- Switched to the `christoph-dfinity/tree-sitter-motoko` grammar.
- Improved syntax highlighting; `system` types are highlighted as `type.special`.

## 0.0.1 - 2025-05-17

Initial release.

### Added

- Motoko syntax highlighting, bracket matching, and indentation based on tree-sitter-motoko.
- Motoko language server from `vscode-motoko`, downloaded automatically.
