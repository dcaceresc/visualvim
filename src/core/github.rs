//! Read-only GitHub CLI queries.
use crate::i18n::tr;
use crate::{
    core::platform::tools,
    event::{Message, Sender},
};
use serde_json_lenient::Value;
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum View {
    Issues,
    AllIssues,
    Pulls,
    AllPulls,
}

impl View {
    pub fn args(self) -> (&'static str, &'static str) {
        match self {
            Self::Issues => ("issue", "open"),
            Self::AllIssues => ("issue", "all"),
            Self::Pulls => ("pr", "open"),
            Self::AllPulls => ("pr", "all"),
        }
    }
}

pub struct Item {
    pub label: String,
    pub detail: String,
}

pub fn clean(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .collect()
}

fn parse(bytes: &[u8]) -> Option<Vec<Item>> {
    let data: Vec<Value> = serde_json_lenient::from_slice(bytes).ok()?;
    data.iter()
        .map(|v| {
            let number = v["number"].as_u64()?;
            let title = clean(v["title"].as_str()?).replace('\n', " ");
            let state = v["state"].as_str()?;
            let author = v["author"]["login"].as_str().unwrap_or("—");
            let label = clean(&format!("#{number} {state}  {title}")).replace('\n', " ");
            let branches = match (v["headRefName"].as_str(), v["baseRefName"].as_str()) {
                (Some(from), Some(to)) => format!(" · {from} → {to}"),
                _ => String::new(),
            };
            let body = v["body"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(tr("Sin descripción"));
            let detail = clean(&format!(
                "{label}\n@{author}{branches}\n{}\n\n{body}",
                v["url"].as_str()?
            ));
            Some(Item { label, detail })
        })
        .collect()
}

fn fetch(root: &Path, view: View, search: &str) -> Result<Vec<Item>, String> {
    let (kind, state) = view.args();
    let exe = tools::resolve("gh").map_err(|_| tr("Falta GitHub CLI (gh) en PATH"))?;
    let mut cmd = Command::new(exe);
    let mut fields = String::from("number,title,state,author,url,body");
    if kind == "pr" {
        fields.push_str(",headRefName,baseRefName");
    }
    cmd.current_dir(root)
        .stdin(Stdio::null())
        .env_remove("GH_REPO")
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .args([
            kind, "list", "--state", state, "--limit", "50", "--json", &fields,
        ]);
    if !search.is_empty() {
        cmd.arg("--search").arg(search);
    }
    let output = cmd.output().map_err(|_| tr("No se pudo ejecutar gh"))?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        return Err(if error.contains("auth login") || error.contains("401") {
            tr("Inicia sesión con gh auth login")
        } else if error.contains("remote") || error.contains("git repository") {
            tr("Revisa el remoto de GitHub del proyecto")
        } else {
            tr("Error de gh. Revisa la red, el remoto y gh auth status")
        }
        .into());
    }
    parse(&output.stdout).ok_or_else(|| tr("Respuesta de gh inválida").into())
}

pub fn query(root: PathBuf, view: View, search: String, id: u64, tx: Sender) {
    thread::spawn(move || {
        let _ = tx.send(Message::Github(id, fetch(&root, view, &search)));
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn details_include_branches_and_strip_control_codes() {
        let items = parse(br#"[{"number":7,"title":"fix\u001b","state":"MERGED","headRefName":"feat","baseRefName":"main","url":"https://example.invalid","body":"a\r\nb"}]"#).unwrap();
        assert_eq!(items[0].label, "#7 MERGED  fix");
        assert!(items[0].detail.contains("feat → main"));
        assert!(items[0].detail.ends_with("a\nb"));
        assert!(parse(b"[{}]").is_none());
    }
}
