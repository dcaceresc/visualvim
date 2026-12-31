//! Read-only repository status. Mutations belong to Lazygit.
use crate::event::{Message, Sender};
use crate::i18n::tr;
use std::{
    io::{self, BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
};

fn status(root: &Path) -> io::Result<String> {
    let mut child = Command::new(crate::core::platform::tools::resolve("git")?)
        .current_dir(root)
        .args([
            "--no-optional-locks",
            "-c",
            "core.fsmonitor=false",
            "status",
            "--porcelain=v2",
            "--branch",
            "--",
            ".",
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut branch = None;
    let mut dirty = false;
    for line in BufReader::new(child.stdout.take().unwrap())
        .lines()
        .map_while(Result::ok)
    {
        if let Some(name) = line.strip_prefix("# branch.head ") {
            branch = Some(name.to_owned());
        } else if !line.starts_with("# ") {
            dirty = true;
        }
    }
    if child.wait()?.success()
        && let Some(name) = branch
    {
        return Ok(format!("{name}{}", if dirty { "*" } else { "" }));
    }
    Err(io::Error::other(tr("Sin rama Git")))
}

pub fn refresh(root: PathBuf, id: u64, tx: Sender) {
    thread::spawn(move || {
        let result = status(&root);
        let issue = lazygit_issue(result.is_ok());
        let lines = result.ok();
        let _ = tx.send(Message::Git(id, lines, issue));
    });
}

fn lazygit_issue(repository: bool) -> Option<&'static str> {
    if crate::core::platform::tools::resolve("git").is_err() {
        Some(tr("Lazygit · Falta Git en PATH"))
    } else if !repository {
        Some(tr("Lazygit · Sin repositorio Git disponible"))
    } else if crate::core::platform::tools::resolve("lazygit").is_err() {
        Some(tr("Lazygit · Falta lazygit en PATH"))
    } else {
        None
    }
}
