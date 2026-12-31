# Editor and Explorer

[Español](../editor.md) · **English** · [All guides](README.md)

[IDE manual](manual.md) · [C# troubleshooting](diagnostico.md#local-c-completion-only)

## Explore, search and edit

**F1** opens or focuses Explorer and hides it when focused. At 100 columns or more the default dock leaves at least 76 columns for the editor. In smaller terminals Explorer overlays the editor. Press Esc to return. The visible tree expands the current document path.

Use ↑/↓ or j/k and Enter, or click a folder or file. ← or Backspace collapses or moves to the parent. Tab or a click on the heading switches between solution and directory views. Click × to hide. Projects use ◇, folders use ▾ and ▸ and labels such as C#, F#, {} and MD identify files. Long names keep the extension visible.

### Solution Explorer

Select a project or one of its files. Press **d** for project, assembly, framework and analyzer dependencies or **n** for NuGet `PackageReference` entries with Include or Update and locally declared versions. Click or press Enter to open the declaration. Esc or ← returns. These views read saved XML directly. They skip MSBuild evaluation, imports, transitive resolution and package installation.

### Search and disk changes

F3 or Ctrl+P searches paths. F7 searches literal text. Both use ripgrep from the workspace root and return up to 200 results. Generated directories such as bin, obj, node_modules, dist and target are skipped. See [unified search](manual.md#unified-search).

In normal mode VisualVim checks files every second. Clean buffers reload automatically. If you have local edits too, click **! Compare** or run `:CompareDisk`. Your version appears on the left and the disk copy on the right. Press **q** in the disk copy to return. Review the differences and merge manually before saving.

## Open documents

Click a tab, scroll over the tab bar or use Ctrl+PageUp and Ctrl+PageDown. The active tab shows >. Duplicate names include enough of the path to tell them apart. Click **+N** for hidden tabs, press **Alt+O** or right-click a tab to select it in the list without switching. A • marks the active document, * marks unsaved edits and ! marks a disk conflict.

## Tabs and bulk closing

Drag a tab name onto another to reorder it. Esc or dropping outside a name cancels the drag. Dropping on × leaves the file open. Click × to close a saved tab. In Open documents use these controls.

| Control | Action |
|---|---|
| ↑/↓, j/k, Home/End | Select a document |
| ←/→ | Reorder within pinned or unpinned tabs |
| p | Pin or unpin |
| x | Close the selected tab |
| o / a | Close other saved tabs / all saved tabs |
| Enter / Esc | Open selection / cancel |

Pinned tabs come first. Order and pins persist per workspace. Bulk closing rechecks each buffer and preserves pinned, modified, conflicting and shared documents.

## Editor groups

Use **Window** or Alt+V to split right and Alt+S to split below. Views of the same file share edits and have independent cursors. Click a view or use Alt+W and Alt+B to move between groups. Alt+= equalizes sizes. Alt+Q closes the group and transfers its unique documents to the receiving group.

Tabs and bulk operations apply to the active group. After splitting, press Alt+O and choose a document marked ↗ to bring it in from another group. Enlarge the editor if a split cannot fit. Exit a disk comparison before changing groups.

## Editing and completion

Use **i** for insert, **Esc** for normal mode and **v** for visual selection. Open a file with `:edit path`, switch with `:bnext`, save with Ctrl+S or `:w`, quit with `:q` or save and quit with `:wq`.

In a restored C# project with Roslyn, type `System.Console.` to list members. F12 in normal mode jumps to a definition. The popup follows the cursor and displays up to eight suggestions. ◇ marks functions or methods.

| Key | Action |
|---|---|
| Ctrl+Space or Alt+/ | Request suggestions |
| Ctrl+N / Ctrl+P | Next / previous suggestion |
| Ctrl+Y or Enter with a selection | Accept |
| Ctrl+E | Dismiss and keep typed text |

Without Roslyn, three identifier characters trigger local matches from up to 200 lines on each side. Local completion recognizes ASCII names and skips lines over 4096 bytes. For other languages without a server, manual completion uses Neovim words.

## C# navigation

When symbols are available, Alt+C opens the type picker and Alt+N opens members of the current type. You can click either selector below the tabs. Type to filter, use Backspace to edit, Tab or Shift+Tab to switch, arrows, Home, End or the wheel to browse, click or Enter to jump and Esc to cancel. Local parsing may miss complex signatures or incomplete code. Stale responses are discarded.

## Code map

Click or drag the right column to center a line in the active view. In normal mode `gg`, `50%` and `G` jump to the start, middle and end. The map hides when space is limited. Disable it under **Edit → Options → Editor → Code map**.

The visible range uses █ and reverse video. E, W and ! indicate errors, warnings or both. ● marks a breakpoint, ◆ a breakpoint with an error and ◇ one with a warning. Click the gutter or press F9 to toggle a breakpoint. The map reflects Neovim diagnostics and breakpoints for the active file.
