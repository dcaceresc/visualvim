# VisualVim tests

[Español](README.md) · **English**

From the repository root, build the Release binary before integration testing. Rebuild it after changes to Rust or embedded resources.

```sh
cargo test --locked
cargo build --release --locked
node tests/run.mjs --list
node tests/run.mjs
```

The [runner](run.mjs) launches one process per test in sequence and stops at the first failure. Rust unit tests live alongside the modules. Select groups with `node tests/run.mjs editor ui` or repeat the printed command, for example `node tests/editor/check_tabs.mjs`.

| Group | Coverage |
|---|---|
| [editor](editor/) | Editing, tabs, groups, completion, symbols and code map |
| [workspace](workspace/) | Files, search, language, preferences, sessions and recovery |
| [ui](ui/) | Themes, focus, terminal sizes and layout |
| [integrations](integrations/) | Terminal, Lazygit, simulated GitHub CLI and portable package |
| [dotnet](dotnet/) | Build, run, Hot Reload and debugging |
| [linux](linux/) | Native PTY, measurements, selector, navigation, runner, debugger launch and attach |

## Requirements

Use Node.js 22+, Neovim, Git and ripgrep. .NET cases require the SDK, ASP.NET Core 10, NetCoreDbg, local ports and permission to debug your own processes. Linux also requires Python 3. Check the [CI environment](../docs/en/desarrollo.md#verification).

Use a short temporary path on Windows for swap files. File tests use menus for extended shortcuts that ConPTY cannot transmit. Windows runs 18 cases. Linux runs 24 including simulated Zenity and six Python cases. Both use the built-in file picker and a [GitHub CLI stand-in](support/gh.rs) compiled with Rust. Linux tests both launching and attaching to a temporary API.

The [package test](integrations/check_package.mjs) requires tar. It verifies the checksum, extracts to a path with spaces and accents, checks both installation guides, editing, saving and incomplete resources, and launches an isolated executable against a project with its own assets/nvim.

## Optional checks

```sh
node tests/workspace/check_search.mjs --roslyn
node tests/integrations/check_lazygit.mjs --real
```

These use real tools in temporary projects. On Linux, [visual captures](../docs/en/desarrollo.md#visual-checks-and-ui-33-captures) test clicks at five sizes.

## Repeat the UI-34 comparison

Run `node tests/ui/check_ui.mjs --capture` for text grids in `target/ui-34/linux/` or `target/ui-34/win32/`. The test checks cursor placement across resizes with unsaved edits. To compare with UI-29, start with a fresh reference directory.

```sh
cargo build --release --locked
git archive --format=tar -o target/ui29.tar 7f515b0 prototype colors
mkdir target/ui29
tar -xf target/ui29.tar -C target/ui29
cargo build --release --locked --manifest-path target/ui29/prototype/Cargo.toml
node tests/support/benchmark.mjs target/ui29/prototype/target/release/visualvim target/release/visualvim
```

Append .exe to both executable paths on Windows. Keep the reference directory throughout. The [benchmark](support/benchmark.mjs) alternates binaries three times, types 60 characters per session and verifies saved files. Linux needs /proc and getconf. Windows uses PowerShell and CIM for working set and CPU times. See the [historical results in Spanish](../PLAN-UI.md#registro-de-cierre).

## Add a test

Create `check_*.mjs` in a group or `check_*.py` in linux/. Use temporary projects and isolated state. Verify automatic discovery with `node tests/run.mjs --list`. Register new groups in the runner and [CI](../.github/workflows/ci.yml).

[Terminal support](support/terminal.mjs) reconstructs the screen for Node and captures. The [Python PTY helper](linux/terminal.py) isolates state and waits for responses. The [API helper](linux/api.py) creates temporary .NET applications and checks ports and processes.
