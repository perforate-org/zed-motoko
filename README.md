# Motoko and Candid Language Support for Zed

[![Zed Extension][zed-extension-badge]][zed-extension-url]
[![License][license-badge]][license-url]

[zed-extension-badge]: https://img.shields.io/badge/Zed%20Extension-%230951CF?style=flat&logo=zedindustries&logoColor=white&labelColor=black
[zed-extension-url]: https://zed.dev/extensions/motoko
[license-badge]: https://img.shields.io/badge/License-Apache_2.0_OR_MIT-blue.svg?style=flat&labelColor=black&color=blue
[license-url]: #license

<p align="center">
  <img src="https://github.com/perforate-org/zed-motoko/raw/main/assets/zed_motoko_icon_256.avif" alt="Zed Motoko Icon" />
</p>

Motoko and Candid language support for [Zed](https://zed.dev/), allowing you to develop applications easily for [Internet Computer](https://internetcomputer.org/).

- Tree-sitter for Motoko: [christoph-dfinity/tree-sitter-motoko](https://github.com/christoph-dfinity/tree-sitter-motoko)
- Tree-sitter for Candid: [perforate-org/tree-sitter-candid](https://github.com/perforate-org/tree-sitter-candid)
- Language Server for Motoko: A part of [caffeinelabs/vscode-motoko](https://github.com/caffeinelabs/vscode-motoko)

## Prerequisites

For certain tasks:

- [icp-cli](https://github.com/dfinity/icp-cli)
- [Mops](https://docs.mops.one/quick-start)
- [mo-dev](https://github.com/caffeinelabs/motoko-dev-server#readme)
- [dfx](https://internetcomputer.org/docs/building-apps/getting-started/install) (legacy): for `dfx deploy --playground`, which has no icp-cli equivalent, and for `mo-dev --generate` / `mo-dev --deploy`, which use dfx

## Features

### Running tests

A run button appears next to `test(...)` and `suite(...)` calls from [mo:test](https://mops.one/test). It runs `mops test` for the current file.

### Tasks

Project-wide tasks:

- `icp network start -d`, `icp deploy`, `icp network stop`: Run a local network and deploy with icp-cli
- `dfx deploy --playground`: Deploy to the free, temporary playground (requires dfx)
- `mops sources`, `mops update`
- `mo-dev --generate`, `mo-dev --deploy`, `mo-dev --test` (`--generate` and `--deploy` require a dfx project)

Tasks for the current file:

- `moc -r`: Run the file with the interpreter, using the `moc` from the `[toolchain]` section of `mops.toml`, or the one bundled with dfx (or `moc` on `PATH`) if none is configured
- `mops check`: Type-check the file (and lint it if lintoko is configured)

To add your own tasks, such as other `dfx` commands, define them in your project's `.zed/tasks.json`.

### Snippets

Snippets are available for common constructs, such as `actor`, `pubquery`, `pubshared`, `switchopt`, `switchres`, `test`, and `suite`. See [snippets/motoko.json](./snippets/motoko.json) for the full list.

## Configuring

### Language Server Binary

To use your own build of the language server, set `binary.path` (and optionally `binary.arguments`, which defaults to `["--stdio"]`):

```jsonc
{
  "lsp": {
    "motoko-language-server": {
      "binary": {
        "path": "/path/to/motoko-language-server",
        "arguments": ["--stdio"]
      }
    }
  }
}
```

### Formatter

The Motoko formatter is based on Prettier, and you can configure it for each project using `.prettierrc`.
For detailed configuration instructions, please refer to [caffeinelabs/prettier-plugin-motoko](https://github.com/caffeinelabs/prettier-plugin-motoko?tab=readme-ov-file#customization).

Additionally, you can disable the formatter using Zed's settings:

```jsonc
{
  "lsp": {
    "motoko-language-server": {
      "initialization_options": {
        "formatter": "none" // "prettier" by default
      }
    }
  }
}
```

## Development

To develop this extension, see the [Developing Extensions](https://zed.dev/docs/extensions/developing-extensions) section of the Zed docs.

To contribute to this extension:

1. Clone the repository
2. Make your changes
3. Test with Zed
4. Submit a pull request

## License

This project is licensed under either of [Apache License, Version 2.0](./LICENSE-APACHE) or [MIT License](./LICENSE-MIT) at your option.
