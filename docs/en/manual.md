# VisualVim IDE manual

[Español](../manual.md) · **English** · [All guides](README.md)

## First session

Install [VisualVim and Neovim 0.12+](../../INSTALL.en.md). In a terminal or Herdr pane, run `visualvim --doctor` and then `visualvim .`. The default is the current folder. You can also pass a project, solution or file. From source use `cargo run --release --locked -- .`.

1. Spanish is the default. Press **Alt+,**, type `language`, press → to select **English**, then **Enter**. See [language settings](configuracion.md#language).
2. Press **F1**, select a file with the arrows and press **Enter**, or press **Ctrl+O**.
3. Press **i** to type. The status bar shows **INSERT**. Press **Esc** to return to **NORMAL**.
4. Save with **Ctrl+S** or type `:w` and press **Enter** in normal mode. Use **File → Save As…** for a new name.
5. **Alt+H** shows shortcuts for the focused panel. Close help with **Esc** and quit with **File → Exit**.

## Guides by task

[Edit and navigate](editor.md) · [Build and debug .NET](dotnet.md) · [Customize the layout and recover drafts](configuracion.md) · [Diagnose problems](diagnostico.md)

## Home, help and commands

Opening a folder, project or solution displays the path and clickable shortcuts. Press **i** for a new document. A file passed on the command line opens directly.

**F6** groups build, run, debug and diagnostic tasks. Press **/** to filter, **Esc** to clear the filter and **Esc** again to close. **F6** followed by **w** runs Hot Reload.

## Top bar and search

Press **Alt+M** for File. Use ← and → to change menus, ↑ and ↓ to select, Home and End for the first and last items, Enter to run and Esc to return. Click a heading and an item to do the same. Below 100 columns, **Menu** groups all nine menus. Use → to enter a group. During a task the bar shows execution controls and **Alt+M** still opens menus.

**Edit** contains search and options. **View** controls panels. **Git** opens Lazygit and GitHub queries. **Build** and **Debug** follow the session state. **Tools** offers tasks and themes, **Window** controls splits and **Help** shows shortcuts. Click VisualVim or the target, or press **F2**, to select a project, profile and configuration.

### File menu

| Action | Shortcut |
|---|---|
| New → Project or solution | Ctrl+Shift+N |
| Open → Project or solution | Ctrl+Shift+O |
| Open → Folder | Ctrl+Shift+Alt+O |
| Open → File | Ctrl+O |
| Save | Ctrl+S |
| Save As… | Use the menu |
| Save All | Ctrl+Shift+S |
| Exit | Alt+F4 |

Open a submenu with Enter or a click. Esc or ← goes up one level. For a new .NET project use Tab to choose Console, Library, Web API or Empty solution. Enter a new folder name. VisualVim runs `dotnet new` without restoring packages and opens the folder. Save files and stop tasks before switching workspaces. Switching restarts the integrated terminal. Open → File adds a tab to the current workspace.

In the built-in picker, type a path or browse with ↑, ↓ and Enter. Backspace on empty input goes up a directory. In Open → Folder, Enter without a selection opens the current folder. Save As and the first save of an unnamed file use Zenity or GTK 4 with PyGObject on Linux, or Windows Forms via PowerShell on Windows. The built-in picker works without a desktop. Set `VISUALVIM_TUI_FILES=1` to force it.

## Unified search

Press **Ctrl+P** in normal mode or click the search box. Tab and Shift+Tab cycle through Files, Text, Symbols and Commands, preserving the query. Click a mode to select it. Ctrl+U clears the query. Use arrows and Enter, or click a result. Esc restores the original focus.

- F3 and F7 search files and text with ripgrep. At 88 columns and 8 rows or more, preview reads up to 512 KiB from disk and shows up to 512 characters per line. Binary files are skipped. The first text match is highlighted. A changing result list cancels an in-progress click.
- Symbols shows its source, local analysis or Roslyn. Search for `Order.Save` to disambiguate names. Alt+C and Alt+N open the type and member pickers.
- Press Ctrl+P then Shift+Tab and type `options` to find Options. This also works for actions whose shortcuts the desktop intercepts. A dash means no shortcut. Unavailable actions require a different context.

## Focus and status bar

The left badge shows NORMAL, INSERT, VISUAL, REPLACE, COMMAND or the focused panel. **>** marks focus and **•** marks the open file. Set `NO_COLOR=1` before launch for terminal colors with reverse video. Debug marks are ○ pending, ● verified and ▶ paused.

The right side shows the Git branch with `*` for local changes and the .NET target, such as .NET 10.0 from `net10.0`. Conditional or imported framework values may be omitted. Check the installed SDK separately. As space allows, the bar shows the solution, task result, pause reason, line, visual column, indentation, encoding and line ending.

## Output and Terminal

Both start hidden, including after session restore. **View → Output** and **View → Terminal** share one full-width area. A build, run or debug action shows Output. Errors may open Problems and a pause shows the inspector. **F4** focuses or hides Output, **Tab** changes views and **F8** jumps to the next diagnostic. The footer shows unique errors, warnings and retained lines when space allows.

**Alt+J** opens the integrated terminal on demand. It uses a separate Neovim PTY with `pwsh` or `powershell.exe` without profiles on Windows and an absolute `$SHELL` or `/bin/sh` on Linux. Esc returns to the editor. Alt+J hides a focused terminal. Hiding or resizing preserves its directory, environment and processes. Ctrl+C interrupts the foreground command. Type `exit` to end the shell and press Alt+J to start again. Function keys remain IDE shortcuts. F6 tasks run separately. Closing VisualVim closes the terminal.

## Git and Lazygit

Install Git and Lazygit on PATH. Open a repository and press **Alt+G**, click the branch or choose **Git → Open Lazygit**. All version control actions go through Lazygit in a separate terminal. Its shortcuts include **?** for help and **q** to quit. Esc also goes to Lazygit. On exit VisualVim restores focus, refreshes the branch and tree and checks files for external changes. The Alt+J terminal stays independent.

### GitHub queries

With a GitHub remote, `gh` on PATH and `gh auth login` completed, use **Git** or Commands to view open or all issues and pull requests. These read-only views work independently of Lazygit.

Press **/**, enter a GitHub filter such as `author:@me` and press Enter. Browse up to 50 results with arrows or the wheel. Click or press Enter for author, link, description and pull request branches. Esc returns to the list, another Esc closes it and **r** reloads.

## Prototype migration

At startup VisualVim looks for `visualvim-poc` alongside `visualvim` under `$XDG_STATE_HOME` (default `~/.local/state`) or `%LOCALAPPDATA%`. The doctor command reports the destination without migrating.

Only missing files are copied. Originals, logs, caches and swap files stay in place. State includes `theme`, `layout.json`, `settings.json`, `selections/`, `sessions/` and `recovery/`. The embedded editor skips personal plugins.

Preferences and sessions migrate once. Disabling sessions or recovery delays the corresponding import until re-enabled and restarted. This includes `VISUALVIM_NO_SESSION` and `VISUALVIM_NO_RECOVERY`. Busy drafts are checked on the next launch. Markers named `.migrated-poc-*` prevent reimporting discarded drafts. Copies contain plaintext. Discarding a copy leaves its prototype original intact.
