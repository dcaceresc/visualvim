# Install VisualVim

[Español](INSTALL.md) · **English**

Install Neovim 0.12 or later and make sure `nvim` is on PATH. Choose the archive for your OS and architecture. It includes VisualVim, its Neovim runtime and both installation guides. Building from source requires Rust. Packaging also uses Node.js.

## Linux

Save the archive and checksum in the same directory. From there, adjust the version and architecture and run the following commands.

```sh
name=visualvim-0.1.0-linux-x64
sha256sum -c "$name.tar.gz.sha256" &&
mkdir -p "$HOME/.local/opt" "$HOME/.local/bin" &&
tar -xzf "$name.tar.gz" -C "$HOME/.local/opt" &&
ln -s "$HOME/.local/opt/$name/visualvim" "$HOME/.local/bin/visualvim"
"$HOME/.local/bin/visualvim" --doctor
```

Check the destination before replacing an existing link. Add `$HOME/.local/bin` to PATH or run the extracted binary directly.

## Windows

Keep the ZIP and checksum together. Adjust the file name in PowerShell.

```powershell
$name = 'visualvim-0.1.0-windows-x64'
$expected = (Get-Content "$name.zip.sha256" -Raw).Split(' ')[0]
if ((Get-FileHash "$name.zip" -Algorithm SHA256).Hash -ne $expected) { throw 'Checksum mismatch' }
$destination = Join-Path $env:LOCALAPPDATA 'Programs'
Expand-Archive -LiteralPath "$name.zip" -DestinationPath $destination
$folder = Join-Path $destination $name
& (Join-Path $folder 'visualvim.exe') --doctor
```

Add the directory in `$folder` to your user PATH and open a new terminal, or run `visualvim.exe` directly.

## Use and updates

- Run `visualvim .` in a project or supply a solution or file path. Press **Alt+,**, type `language`, select **English** with → and press **Enter**. Spanish is the default. **Alt+H** opens help.
- Keep `assets/nvim` alongside the executable. Check tools and resources with `visualvim --doctor`. Extract the whole bundle into an empty directory if files are missing or versions differ.
- To upgrade, close VisualVim, extract the next version separately and update PATH or the link. Keep the previous directory until you have tested the upgrade. Point back to it to roll back.
- To uninstall, remove the link or PATH entry and the extracted folder. State remains in `$XDG_STATE_HOME/visualvim` (default `~/.local/state/visualvim`) or `%LOCALAPPDATA%\visualvim`.

## Cargo installation

With stable Rust and a checkout, run `cargo install --locked --path .` in the repository root. The standalone binary extracts embedded resources to a temporary directory for each session. Remove it with `cargo uninstall visualvim`.
