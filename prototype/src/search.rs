use crate::Message;
use serde_json_lenient::Value;
use std::{
    io::{self, BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc::{self, SyncSender},
    thread,
    time::Duration,
};

pub struct Hit {
    pub path: PathBuf,
    pub line: u64,
    pub column: u64,
    pub label: String,
}
pub struct Query {
    pub id: u64,
    pub text: bool,
    pub term: String,
}
pub struct Results {
    pub id: u64,
    pub items: io::Result<Vec<Hit>>,
}

fn matched(root: &Path, raw: &str) -> Option<Hit> {
    let doc: Value = serde_json_lenient::from_str(raw).ok()?;
    if doc["type"] != "match" {
        return None;
    }
    let data = &doc["data"];
    let path = data["path"]["text"].as_str()?.trim_start_matches("./");
    let line = data["line_number"].as_u64()?;
    let column = data["submatches"][0]["start"].as_u64()?;
    let text = data["lines"]["text"].as_str()?.trim();
    Some(Hit {
        path: root.join(path),
        line,
        column,
        label: format!("{path}:{line}  {text}"),
    })
}

fn search(root: &Path, q: &Query) -> io::Result<Vec<Hit>> {
    let mut cmd = Command::new("rg");
    cmd.current_dir(root).args([
        "--no-config",
        "--hidden",
        "-g",
        "!**/{.git,.vs,node_modules,bin,obj,dist,target,.angular}/**",
    ]);
    if q.text {
        cmd.args([
            "--json",
            "--smart-case",
            "--fixed-strings",
            "--max-columns",
            "500",
            "--",
            &q.term,
            ".",
        ]);
    } else {
        cmd.arg("--files");
    }
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut hits = vec![];
    let term = q.term.to_lowercase();
    let mut limit = false;
    for raw in BufReader::new(child.stdout.take().unwrap())
        .lines()
        .map_while(Result::ok)
    {
        if q.text {
            if let Some(hit) = matched(root, &raw) {
                hits.push(hit);
            }
        } else if raw.to_lowercase().contains(&term) {
            hits.push(Hit {
                path: root.join(&raw),
                line: 0,
                column: 0,
                label: raw,
            });
        }
        if hits.len() == 200 {
            limit = true;
            let _ = child.kill();
            break;
        }
    }
    let status = child.wait()?;
    if !limit && !status.success() && status.code() != Some(1) {
        return Err(io::Error::other("Error de ripgrep"));
    }
    if !q.text {
        hits.sort_by_key(|h| h.label.len());
    }
    Ok(hits)
}

pub fn worker(root: PathBuf, tx: SyncSender<Message>) -> mpsc::Sender<Query> {
    let (send, rx) = mpsc::channel::<Query>();
    thread::spawn(move || {
        while let Ok(mut q) = rx.recv() {
            while let Ok(new) = rx.recv_timeout(Duration::from_millis(90)) {
                q = new;
            }
            let items = search(&root, &q);
            if tx
                .send(Message::Results(Results { id: q.id, items }))
                .is_err()
            {
                break;
            }
        }
    });
    send
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unicode_match_uses_byte_offset() {
        let raw = r#"{"type":"match","data":{"path":{"text":"./Mi API/a.cs"},"lines":{"text":"ñx"},"line_number":7,"submatches":[{"start":2}]}}"#;
        let hit = matched(Path::new("/root"), raw).unwrap();
        assert_eq!(hit.path, Path::new("/root/Mi API/a.cs"));
        assert_eq!((hit.line, hit.column), (7, 2));
    }
}
