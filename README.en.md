# VisualVim

[Español](README.md) · **English**

VisualVim is a terminal IDE for Linux and Windows. Rust and Ratatui power the interface, embedded Neovim handles editing and a Rust DAP client debugs .NET projects.

[Install](INSTALL.en.md) · [IDE manual](docs/en/manual.md) · [Guides](docs/en/README.md) · [Troubleshooting](docs/en/diagnostico.md) · [Development and tests](docs/en/desarrollo.md)

**Switch to English** by pressing **Alt+,** (Alt and comma), typing `language`, choosing **English** with → and pressing **Enter**. VisualVim defaults to Spanish and [remembers your choice](docs/en/configuracion.md#language).

## Getting started

Install Neovim 0.12 or later with `nvim` on PATH. Extract the [portable package](INSTALL.en.md) and run `visualvim .`. To build from source with stable Rust, run this from the repository root.

```sh
cargo run --release --locked -- .
```

Replace the dot with a folder, solution, project or file path. Use `--doctor` to check available tools.

Run `cargo install --locked --path .` for a standalone installation. With Node.js 22 or later and `tar`, run `node tools/package.mjs` to create a portable package and SHA-256 checksum in `target/dist/`.

On first launch, VisualVim [imports prototype settings, sessions and drafts](docs/en/manual.md#prototype-migration) while preserving the originals and existing destination files.

## Using the IDE

Try a [.NET console app](docs/en/dotnet.md), learn [editor shortcuts](docs/en/editor.md) or [restore sessions and documents](docs/en/configuracion.md#restore-a-workspace).

| Shortcut | Action |
|---|---|
| F1 | Show Explorer |
| F2 | Choose startup project and profile |
| Ctrl+P | Search files, text, symbols and commands |
| Ctrl+S | Save |
| F6 | Open .NET tasks |
| F9 | Toggle breakpoint |
| F5 | Start or continue debugging |
| F4 | Toggle Output |
| Alt+J | Toggle Terminal |
| Alt+G | Open Lazygit |
| Alt+H | Show help for the focused panel |

## Optional tools

- Use the .NET SDK to build and run projects, NetCoreDbg to debug them and Roslyn for C# navigation and completion.
- Install ripgrep (`rg`) for workspace search.
- Git shows the branch and local changes. Click the branch to open Lazygit.
- To browse issues and pull requests from Git, install GitHub CLI and run `gh auth login`.
