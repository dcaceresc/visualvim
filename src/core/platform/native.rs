use crate::i18n::tr;
// Native dialogs perform their own overwrite confirmation. Keep paths out of scripts.
use crate::core::platform::tools;
use std::{
    io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn save(dir: &Path, current: Option<&Path>) -> Option<Command> {
    if std::env::var_os("VISUALVIM_TUI_FILES").is_some() {
        return None;
    }
    let name = current.and_then(Path::file_name).unwrap_or_default();
    #[cfg(unix)]
    let mut cmd = {
        if std::env::var_os("DISPLAY").is_none() && std::env::var_os("WAYLAND_DISPLAY").is_none() {
            return None;
        }
        if let Ok(zenity) = tools::resolve("zenity") {
            let mut c = Command::new(zenity);
            c.args([
                "--file-selection",
                "--save",
                "--confirm-overwrite",
                tr("--title=Guardar como"),
                "--filename",
            ])
            .arg(dir.join(name));
            c
        } else {
            let mut c = Command::new(tools::resolve("python3").ok()?);
            c.args(["-I","-c",r#"
import gi, sys
gi.require_version("Gtk", "4.0")
from gi.repository import Gtk, Gio, GLib
Gtk.init()
loop = GLib.MainLoop()
chooser = Gtk.FileChooserNative.new(sys.argv[3], None, Gtk.FileChooserAction.SAVE, sys.argv[4], sys.argv[5])
chooser.set_current_folder(Gio.File.new_for_path(sys.argv[1]))
if sys.argv[2]:
    chooser.set_current_name(sys.argv[2])
def response(dialog, code):
    loop.quit()
    if code == Gtk.ResponseType.ACCEPT:
        print(dialog.get_file().get_path() or "")
chooser.connect("response", response)
chooser.show()
loop.run()
"#]).arg(dir).arg(name).args([tr("Guardar como"), tr("Guardar"), tr("Cancelar")]);
            c
        }
    };
    #[cfg(windows)]
    let mut cmd = {
        let mut c = Command::new(
            tools::resolve("powershell")
                .or_else(|_| tools::resolve("pwsh"))
                .ok()?,
        );
        c.env("VV_FOLDER", dir)
            .env("VV_NAME", name)
            .env("VV_TITLE", tr("Guardar como"))
            .args([
                "-NoProfile",
                "-STA",
                "-NonInteractive",
                "-Command",
                r#"
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
Add-Type -AssemblyName System.Windows.Forms
$d = New-Object System.Windows.Forms.SaveFileDialog
$d.Title = $env:VV_TITLE
$d.InitialDirectory = $env:VV_FOLDER
$d.FileName = $env:VV_NAME
if ($d.ShowDialog() -eq 'OK') { [Console]::WriteLine($d.FileName) }
"#,
            ]);
        c
    };
    cmd.stdin(Stdio::null());
    Some(cmd)
}

fn choose(cmd: &mut Command) -> io::Result<Option<PathBuf>> {
    let out = cmd.output()?;
    if !out.status.success() {
        if out.status.code() == Some(1) && out.stderr.is_empty() {
            return Ok(None);
        }
        return Err(io::Error::other(tr("Selector no disponible")));
    }
    let path = String::from_utf8(out.stdout).map_err(io::Error::other)?;
    let path = path.trim_end_matches(['\r', '\n']);
    if path.is_empty() {
        return Ok(None);
    }
    if !Path::new(path).is_absolute() {
        return Err(io::Error::other(tr("Destino no válido")));
    }
    Ok(Some(path.into()))
}

pub fn request_save(dir: &Path, current: Option<&Path>, tx: &crate::event::Sender) -> bool {
    use crate::{core::workspace::files::ResultMessage, event::Message};
    let Some(mut command) = save(dir, current) else {
        return false;
    };
    let tx = tx.clone();
    std::thread::spawn(move || {
        let result = choose(&mut command);
        let _ = tx.send(Message::Files(ResultMessage::Native(result)));
    });
    true
}
