# Run and debug .NET

[Español](../dotnet.md) · **English** · [All guides](README.md)

[IDE manual](manual.md) · [Troubleshooting](diagnostico.md)

## First console app

Install the .NET SDK and, for debugging, NetCoreDbg. Check paths with `visualvim --doctor`.

1. Open a workspace without an existing `Saludo` folder.
2. Choose **File → New → Project or solution**. Select **Console** with Tab, enter `Saludo` and press Enter. Alternatively run `dotnet new console --name Saludo --no-restore` and then `visualvim Saludo`.
3. Press F2, verify the startup target and Debug configuration and press Esc.
4. Press F6 then **r**. The first build restores packages. Look for `Hello, World!` in [Output](manual.md#output-and-terminal).
5. Open Program.cs with F1. On Console.WriteLine press F9 then F5. When ▶ appears, press F5 again to finish.

## Choose the startup project

Press **F2** or click the target in the top bar. Navigate with arrows or j/k and press Enter or click to select a solution, application or profile. Configuration toggles Debug and Release. Selections save immediately. Esc or F2 closes the picker.

Discovery walks up from the initial path to the first directory with solutions or the repository root. Multiple solutions open the picker. A `.sln` or `.slnx` path selects that solution and a `.csproj` opens a standalone project. Opening another buffer keeps the workspace. Use **File → Open → Folder** to switch.

VisualVim queries `dotnet sln … list` in the background with local parsing as fallback. Initial classification reads project XML. On a trusted project press **e** then **s** to evaluate OutputType and IsTestProject with MSBuild. Evaluation can load repository code. The result is cached for that configuration during the session.

The first available application is selected, preferring https. Only profiles with `commandName` set to `Project` are offered. The project path, profile name and configuration are saved per solution under [the state directory](configuracion.md#options) in `selections/`. Profile environment variables stay in the project. Missing selections fall back to available ones. Opening the picker alone does not build or start services.

## Build and run on Linux and Windows

Press F6 or choose **Tools → .NET tasks**. Click a task, select with arrows and Enter or use the letters below.

| After F6 | Action | Direct shortcut |
|---|---|---|
| b | Build solution or standalone project | Ctrl+Shift+B |
| r | Build and run selected application | Ctrl+F5 |
| w | Hot Reload with `dotnet watch` | |
| i | Restart last task with original settings | |
| x | Cancel, stop or disconnect | Shift+F5 |
| o | Toggle panel without stopping | F4 focuses or hides |
| m / e | Show Problems / next problem | F8 for next |

If prompted, press **s** to save all and continue or Esc to cancel. Resolve unnamed files or write failures before retrying. Builds can restore packages and run MSBuild tasks. Use trusted projects. Check API startup code, connection strings and launch profiles for automatic migrations or seeding. Test against isolated data.

### Session controls

One task runs at a time. The bar offers cancellation while building, stop and restart for launched processes, step controls when paused and disconnect for an attached process. F6 also works in narrow terminals.

Windows uses Job Objects to stop child processes. Linux sends SIGINT to the owned process group and waits up to three seconds before forced termination. Processes that start their own session may escape the group. Standard input is closed. For interactive programs use Alt+J and `dotnet run --project path/to/app.csproj`.

## Problems and output

Output retains 2,000 entries and splits long lines into 8 KiB chunks. F4 focuses the panel. Use arrows to browse, End to follow, Enter or a click to open an error and Esc to return. Tab switches views. In Problems press **f** to cycle all, errors and warnings. F8 jumps to the next location.

Errors (×) precede warnings (!). Counts cover all filters. VisualVim groups repeated English and Spanish MSBuild messages and keeps up to 2,000 distinct diagnostics per task. A new run resets them. Hot Reload accumulates them. Output preserves messages without a recognized location or format.

## Debug with F5

Install [NetCoreDbg](https://github.com/Samsung/netcoredbg). VisualVim checks `VISUALVIM_NETCOREDBG` first, then PATH and finally the latest compatible global EasyDotnet installation containing a debugger for this platform and executable architecture (x64 or ARM64). Correct or unset an invalid override.

Select an executable and Debug with F2. Click the margin on an executable line. Press F5, then trigger the endpoint if debugging an API. The first frame and its variables appear when execution pauses.

| Key | After F6 | Action |
|---|---|---|
| F5 | d | Start or continue |
| F9 | p | Toggle breakpoint |
| F10 | n | Step over |
| F11 | l | Step into |
| Shift+F11 | u | Step out |
| Shift+F5 | x | Stop or disconnect |
| | a | Attach to an authorized local .NET PID |
| | v | Switch between variables and output |

Rust builds and resolves TargetPath, RunWorkingDirectory and RunArguments with MSBuild. Project profiles can supply workingDirectory, commandLineArgs, applicationUrl and environmentVariables. DAP launches the assembly directly without a browser or a second `dotnet run`. Attach keeps the existing environment and disconnect requests that the process continue.

○ marks a requested breakpoint, ● a verified one. The marker returns to ○ at session end. The debugger may resolve a different executable line. Validation used a single target framework.

## Inspect a pause

F4 focuses the panel. Tab cycles Variables, Stack and Output. Click a heading or use ←/→ for the lists. At 80 columns or more both lists fit side by side. The inspector displays up to 12 frames and 50 locals without object expansion.

Browse with arrows, j/k, Home, End or the wheel. Enter or a click on a local frame opens its source and refreshes variables. Unavailable frames are dimmed. • marks the inspected frame while ▶ keeps the execution position. Lists scroll independently and changing frames resets the variable position. Esc returns to editing while paused.
