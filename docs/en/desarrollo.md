# Develop and verify VisualVim

[Español](../desarrollo.md) · **English** · [All guides](README.md)

## Scope

The single Rust package builds `visualvim`. Ratatui draws the interface and Neovim 0.12+ handles editing through MessagePack-RPC. The editor uses `NVIM_APPNAME=visualvim` and skips personal plugins. See the [architecture guide](integracion-rust.md).

## Build on Windows and Linux

Install stable Rust and put nvim on PATH. From the repository root run `cargo test --locked` and `cargo build --release --locked`. Open a file using the appropriate platform command.

```powershell
.\target\release\visualvim.exe README.md
```

```sh
./target/release/visualvim README.md
```

Replace the path with a folder, solution or project, or use `--doctor` to [check tool paths](diagnostico.md).

## Install and distribute

With stable Rust, Node.js 22+ and tar, run `node tools/package.mjs` on each target system. This builds Release using Cargo.lock and creates a tar.gz on Linux or ZIP on Windows plus SHA-256 in `target/dist/`. Users install Neovim and optional tools separately. See [installation and rollback](../../INSTALL.en.md).

The binary resolves its real location through symlinks and checks adjacent assets/nvim against embedded resources. Without that directory, a standalone Cargo installation extracts Lua and C# syntax into temporary storage, cleaned up on normal exit. Palettes are compiled into the executable.

## Verification

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --release --locked
node tests/run.mjs
```

[GitHub Actions](../../.github/workflows/ci.yml) runs on pushes, pull requests and manual dispatch on Ubuntu 24.04 and Windows Server 2025 x64. The jobs use stable Rust, rustfmt, Clippy, Node.js 24 and .NET SDK 10. The [CI installer](../../.github/scripts/ci-tools.ps1) verifies downloads of Neovim, ripgrep and NetCoreDbg with SHA-256 before extraction. Each job checks tool versions, runs the Release doctor and reports each test group separately.

See the [test guide](../../tests/README.en.md) for prerequisites, temporary workspaces and individual commands. Workspace tests cover file handling, recovery, translated settings and session restore. Integrations cover the shell, packaging and simulated GitHub CLI. .NET tests use temporary projects and local ports with permission to debug child processes. They check cancellation, restart, Hot Reload, breakpoints, stepping, launch and attach. To check real Roslyn and Lazygit separately, run the following.

```sh
node tests/workspace/check_search.mjs --roslyn
node tests/integrations/check_lazygit.mjs --real
```

### Linux PTY checks

```sh
python3 tests/linux/check_terminal.py
python3 tests/linux/check_selector.py
python3 tests/linux/check_navigation.py
python3 tests/linux/check_runner.py
python3 tests/linux/check_debug.py
python3 tests/linux/check_debug.py --attach
```

The debug test launches a temporary API and checks parameters, stepping, HTTP responses, process ID and port. Attach connects to an existing temporary API, verifies a breakpoint and disconnects before checking that the API still responds.

## Editing themes and labels

1. Review the [classic palette](../../assets/colors/visualstudio.json), [TUI palette](../../assets/colors/visualstudio-tui.json) and [theme module](../../src/ui/theme/mod.rs). Palette provides colors. Theme builds semantic styles for controls and interaction states.
2. Use `ui::theme()` in controls and `Theme::editor_highlights` for Neovim groups. Rust supplies JSON through VISUALVIM_COLORS. [init.lua](../../assets/nvim/init.lua) applies the groups and clears the variable.
3. For IDE text use [the translation catalog](../../src/i18n.rs) before measuring labels or filtering commands. Preserve paths, source text and tool output. Test both languages with `node tests/workspace/check_settings.mjs`.
4. Rebuild and restart after changes. Run Rust contrast tests and `node tests/editor/check_editor.mjs` to verify the loaded Neovim groups.

## Visual checks and UI-33 captures

Run `node tests/ui/check_ui.mjs` to resize within one session. Check that focus, mode and debugger warnings remain visible when position and search labels shrink. Use F2 to view the full target.

On Linux, build Release and run `node tools/visual/capture.mjs`. Output defaults to `target/ui-33/`. Pass a directory to change it. Install Node.js 22+, Neovim, Git, .NET SDK 10, a C compiler, libvterm headers and rsvg-convert. JetBrainsMono Nerd Font reproduces the reference typography.

The script compiles a temporary solution at five sizes, including 100×30 and 140×40. It also captures Home and Terminal in the wide view. Local completion keeps results consistent. The renderer replays the PTY with libvterm and draws the cursor at its recorded position. Fonts, cursor shapes and default colors vary by emulator.
