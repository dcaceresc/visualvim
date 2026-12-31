# Settings and sessions

[Español](../configuracion.md) · **English** · [All guides](README.md)

[IDE manual](manual.md) · [Troubleshooting](diagnostico.md)

## Language

Spanish is the default. Press **Alt+,** (Alt and comma) and type `language` or `idioma`. In Spanish, the setting is under **Editar → Opciones → Apariencia → Idioma / Language**. In English, use **Edit → Options → Appearance → Language / Idioma**.

Choose **English** or **Español** with ← or →. Enter applies the change immediately and saves it across workspaces. Esc cancels. F5 followed by Enter restores all defaults, including Spanish. The `language` key in `settings.json` accepts `"es"` and `"en"`. Missing or invalid values use Spanish. External tools keep their own language.

## Options

Type to search all categories. Search ignores accents. Tab and Shift+Tab switch categories and clear the query, including in narrow terminals without the sidebar. Use arrows or the wheel to select and ←/→ or a click to change a value. F5 prepares defaults. Enter saves and Esc cancels even after F5.

| Category | Settings |
|---|---|
| Editor | Line numbers, relative numbers, wrapping, invisible characters, C# navigation and code map |
| Appearance | Theme, current line highlighting and language |
| Recovery | Automatic backups every 1, 3, 5, 10 or 30 seconds |
| Workspace | Restore sessions per folder and remember Explorer visibility |

Global settings live in `settings.json` under `%LOCALAPPDATA%\visualvim` on Windows or `$XDG_STATE_HOME/visualvim` on Linux (default `~/.local/state/visualvim`). The following paths are relative to that directory.

## Theme picker

Use **Alt+T** and ↑/↓ or k/j to preview Visual Studio TUI (default), Light, High contrast, VisualVim dark or Visual Studio dark. Enter or a click saves the choice across projects. Esc or Alt+T restores the previous theme marked •. The picker shares the `theme` file with Options. Legacy `dark` settings keep VisualVim dark. If writing fails, the selection lasts for the current session.

### Neovim colors, icons and C# highlighting

Neovim adjusts its background and receives shared colors for selections, matches, completion, breakpoints and paused lines. The [TUI palette](../../assets/colors/visualstudio-tui.json) distinguishes the current line number, matching brackets and C# calls. File labels use text and symbols. Set `NO_COLOR=1` to use terminal colors. Bold, reverse video, underlines and focus markers remain available. Theme choices can still be saved.

## Resizing and docking

Drag the Explorer border to change its width (initially 23%) or the horizontal divider to set the bottom height (25%). Press Esc to cancel. Docked Explorer needs 24 columns and leaves 76 for the editor. On narrower screens F1 opens an overlay.

Use **View** to move Explorer left or right. Click ◆ to auto-hide a panel when focus leaves, or ◇ to pin it. Alt+Z maximizes or restores the editor. F1, F4 and Alt+J temporarily expose Explorer, Output and Terminal. During a task Output stays visible until hidden or replaced. Hiding Terminal keeps its shell alive.

Sizes, docking and auto-hide preferences are saved in `layout.json`. Maximization lasts for one session. **View → Reset layout** restores the initial sizes and hides the bottom panel.

## Focus, tabs and Home links

The focused heading or tab has > and an underline. • identifies the active file and · remembers the previous tree position. F1 resumes tree navigation. Selected rows use a highlighted background or reverse video. At very small sizes Home shows a compact typing hint.

Hovering underlines controls in terminals that report motion. Press and release within the same control to activate it. Dragging outside cancels even if the pointer returns. Resizing, losing focus or changing execution phase also cancels a pending click.

## Restore a workspace

After saving, close with `:qa` or use `:wqa` to save and exit. Reopening the same root restores tab order, pins, splits, active group, cursors and Explorer visibility from `sessions/`. A file supplied at startup receives focus. The bottom panel starts hidden. Terminals, tasks and debugging start on request.

Sessions reopen existing files inside the root from disk. Unsaved text and unnamed buffers require separate recovery. Forced termination can prevent a session update. Set `VISUALVIM_NO_SESSION=1` to skip reading and replacing the previous session. Global preferences still apply.

## Document recovery

By default VisualVim checks modified documents, including unnamed buffers, about once a second and updates changed copies under `recovery/`. After a crash reopen the same root. The newest drafts appear first. If Neovim shows E325, use Space at the pager and open the original read-only to preserve its swap file.

| Key | Action |
|---|---|
| Enter or r | Recover into a new unnamed tab |
| Esc | Defer pending copies to the next launch |
| d | Request removal of the selected copy |
| s / Esc at confirmation | Delete that copy / cancel |

Review the recovered text and use `:saveas new-path` to preserve it separately. Saving or discarding edits removes the corresponding copy. `:qa!` deliberately discards pending edits, including recovered tabs. Changes after the last backup can be lost.

**Backups contain plaintext.** Set `VISUALVIM_NO_RECOVERY=1` before launch to disable reading and creating them. Existing copies remain. Recovery, session restore and Neovim swap files are independent. Environment overrides take priority over saved options.
