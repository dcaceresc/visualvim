# Troubleshooting VisualVim

[Español](../diagnostico.md) · **English** · [All guides](README.md)

## Check tools

Run these in the terminal used to launch the IDE.

```sh
visualvim --version
visualvim --doctor
nvim --version
```

For local builds use `./target/release/visualvim` on Linux or `.\target\release\visualvim.exe` on Windows. The doctor lists resolved paths, resources and preferences. It checks availability without running tools or checking versions. Editing requires Neovim 0.12 or later.

## Common problems

| Symptom | Check |
|---|---|
| Command missing | Try the full path and check PATH against the [installation guide](../../INSTALL.en.md). |
| Incompatible resources | Extract the complete package into an empty folder. Keep the binary and assets/nvim from the same version. |
| E303 on Windows | Check swap directory permissions and try a shorter path. |
| F3 or F7 returns nothing | Check the workspace root and whether the doctor finds rg. |
| Shortcut intercepted | Use Alt+M or Ctrl+P followed by Shift+Tab to find a command. |
| Save As opens a graphical dialog | Set `VISUALVIM_TUI_FILES=1` to force the [built-in picker](manual.md#file-menu). |
| Program needs input | Use View → Terminal and `dotnet run --project path/to/app.csproj`. F6 tasks have closed stdin. |
| Project will not run | Check `dotnet --list-sdks`, select an executable with F2 and review View → Problems. |
| F5 fails | Check [NetCoreDbg discovery](dotnet.md#debug-with-f5) and the `VISUALVIM_NETCOREDBG` override. |
| Alt+G fails | Open a Git repository and check that Git and Lazygit are detected. |
| Issues or pull requests missing | Verify the GitHub remote and `gh auth status`. Run `gh auth login` if needed and reopen the [query](manual.md#github-queries). |
| Tabs or edits missing | Check the workspace root, state directory, [session](configuracion.md#restore-a-workspace) and [recovery](configuracion.md#document-recovery) settings. |
| Interface in Spanish | Press Alt+, and search for `language`. Choose English with → and press Enter. |

## Local C# completion only

Open a restored project and check that the doctor finds Roslyn. VisualVim looks for nvim, rg and dotnet in absolute PATH directories. For Roslyn it also searches .dotnet/tools under DOTNET_CLI_HOME and your home directory. Windows uses the .exe or resolves the relative .store executable from roslyn-language-server.cmd. Keep both together when moving the tool.

With .NET SDK 10 or later, install the server if missing and reopen the editor.

```sh
dotnet tool install --global roslyn-language-server --prerelease
```
