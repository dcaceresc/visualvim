# VisualVim as a Rust application

[Español](../integracion-rust.md) · **English** · [All guides](README.md)

The integration branch `feat/visualvim-rust` targets `main`. Launch the single IDE binary with `cargo run --locked -- .`. Neovim is the embedded editing engine. The [original architecture notes](../../propuesta.md#3-arquitectura-que-se-mantiene) are in Spanish.

## Structure and responsibilities

A single Cargo package uses Ratatui, worker threads and channels. Neovim communicates over MessagePack-RPC. Terminal and Lazygit use independent processes.

| Path | Responsibility |
|---|---|
| [src/main.rs](../../src/main.rs) | Arguments, diagnostics, startup and terminal restoration |
| [src/app](../../src/app/mod.rs) | Workspace state, input routing, RPC responses, tasks and rendering |
| [src/event](../../src/event/mod.rs) | Keyboard, mouse, resize events and message queue |
| [src/config](../../src/config/mod.rs) | State paths, JSON, preferences, sessions, migration and recovery |
| [src/i18n.rs](../../src/i18n.rs) | Spanish defaults and English UI labels |
| [src/ui](../../src/ui/mod.rs) | Layout, rendering, focus and clickable regions |
| [src/core](../../src/core/mod.rs) | Editor transport, workspace, platform and development tools |
| [assets](../../assets/) | Neovim scripts, C# syntax and color palettes |
| [tests](../../tests/README.en.md) | Integration runner and shared test fixtures |
| [tools](../../tools/) | Native packages and visual captures |

The shared event reader forwards input to the active workspace queue. Each workspace owns its Neovim process. Switching waits for the previous process to close. The loop waits for messages when idle and checks task progress every 40 ms during execution. The application chooses actions, the UI returns hit targets and services report data or errors without importing Ratatui or Crossterm.

### UI modules

| Module | Responsibility |
|---|---|
| [bars](../../src/ui/bars/mod.rs) | Menus, execution controls and status |
| [layout](../../src/ui/layout/mod.rs) | Panel sizes, docking and controls |
| [explorer](../../src/ui/explorer/mod.rs) | Files, dependencies and NuGet |
| [editor](../../src/ui/editor/mod.rs) | Grid, tabs, groups, symbols and code map |
| [bottom](../../src/ui/bottom/mod.rs) | Output, Problems, inspection and Terminal |
| [dialogs](../../src/ui/dialogs/mod.rs) | Files, projects, search, tasks, help, GitHub, options and recovery |
| [theme](../../src/ui/theme/mod.rs) | Palettes, styles and theme picker |

The [task controller](../../src/app/tasks.rs) determines available actions. Running a project selects Output. The shared bottom area starts hidden and preserves the independent shell when switching views. Search requests a preview when the selection changes and space permits.

### Core services

- [nvim](../../src/core/nvim/mod.rs) owns the editor lifecycle, RPC, resources and redraw events. [terminal](../../src/core/terminal/mod.rs) starts, resizes and closes shell and Lazygit sessions.
- [platform](../../src/core/platform/mod.rs) handles signals, process groups, tool detection and native Save As. [workspace](../../src/core/workspace/mod.rs) discovers paths, lists files and runs ripgrep and previews.
- [dotnet](../../src/core/dotnet/mod.rs) handles solutions, profiles, templates, references, MSBuild and execution. [dap](../../src/core/dap/mod.rs) manages NetCoreDbg sessions and breakpoints.
- [git](../../src/core/git.rs) reads branch, local status and Lazygit availability. [github](../../src/core/github.rs) queries issues and pull requests on demand. Lazygit owns version control.

## Integration progress

Stages INT-01 through INT-13 were completed before the language work. INT-14 remains pending.

| Stage | Work and evidence |
|---|---|
| INT-01 | Branch from UI-29 at `7f515b0`. |
| INT-02 | Remove standalone Neovim profile and launchers. |
| INT-03 | Consolidate UI-30 through UI-33 and IDE adjustments in `dea2975`. Linux checks included 90 Rust tests, build, doctor, Node, Python, real Lazygit and simulated GitHub CLI and save picker. |
| INT-04 | Move Cargo and source to the root. Build and open a file with `cargo run --release -- README.md`. |
| INT-05 | Separate resources and state. [Migration](manual.md#prototype-migration) preserves existing destinations, project keys and privacy settings. |
| INT-06 | Extract application state, event routing and editor transport. |
| INT-07 | Divide the interface into the seven modules above. |
| INT-08 | Extract independent core services and worker results. |
| INT-09 | Group tests and share terminal, temporary API and capture utilities. |
| INT-10 | Run [CI](../../.github/workflows/ci.yml) on Ubuntu and Windows with separate integration groups. |
| INT-11 | Build native archives with SHA-256 and test portable and standalone [installations](../../INSTALL.en.md) outside the checkout. |
| INT-12 | Publish the [manual and guides](README.md). |
| INT-13 | Validate UI-34 at `c360eb8` on Linux and Windows 11. Historical evidence in `462df2a` covers five terminal sizes, editing, recovery, builds, debugging, Hot Reload, terminal and distribution. Roslyn and Lazygit were real and GitHub CLI was simulated. See the [Spanish record](../../PLAN-UI.md#registro-de-cierre). |
| INT-14 | Prepare the integration pull request. |

## Integration criteria

Keep moves separate from functional changes and unit tests beside Rust modules. Compare with the target branch and review new files. Include [format, Clippy, tests and visual checks](desarrollo.md#verification), installation and rollback instructions in the integration review.

Check both native platforms with temporary prototype data and pre-existing preferences. Open a folder and .NET solution, save, close and recover files. Verify build, run, debugging, Hot Reload and cleanup. Confirm mutually exclusive bottom views, mode, branch placement, Lazygit click and GitHub queries. Verify startup without personal plugins from a path containing spaces.
