use crate::core::{platform::tools, workspace::Workspace};
use crate::i18n::tr;
use std::{
    fs, io,
    path::Path,
    process::{Command, Stdio},
};

pub const TEMPLATES: &[(&str, &str)] = &[
    ("Consola", "console"),
    ("Biblioteca", "classlib"),
    ("API web", "webapi"),
    ("Solución vacía", "sln"),
];

fn create(path: &Path, template: usize) -> io::Result<Workspace> {
    let exe = tools::resolve("dotnet")?;
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| io::Error::other(tr("Nombre no válido")))?;
    if name.starts_with('-') || name.contains(['\\', '/', ':']) {
        return Err(io::Error::other(tr("Nombre no válido")));
    }
    let &(_, kind) = TEMPLATES
        .get(template)
        .ok_or_else(|| io::Error::other(tr("Plantilla no válida")))?;
    // Reserve an empty directory atomically. Never run dotnet new over an existing project.
    fs::create_dir(path)?;
    let mut command = Command::new(exe);
    command
        .current_dir(path)
        .stdin(Stdio::null())
        .args(["new", kind, "--name", name, "--output", "."]);
    if kind != "sln" {
        command.arg("--no-restore");
    }
    let out = command.output()?;
    if !out.status.success() {
        let reason = String::from_utf8_lossy(&out.stderr);
        return Err(io::Error::other(format!(
            "dotnet new: {}",
            reason
                .lines()
                .next()
                .unwrap_or(tr("Error al crear el proyecto"))
        )));
    }
    Workspace::folder(path)
}

pub fn create_project(path: std::path::PathBuf, template: usize, tx: crate::event::Sender) {
    use crate::{core::workspace::files::ResultMessage, event::Message};
    std::thread::spawn(move || {
        let result = create(&path, template);
        let _ = tx.send(Message::Files(ResultMessage::Created(result)));
    });
}
