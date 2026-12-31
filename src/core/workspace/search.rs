use crate::event::Message;
use crate::i18n::tr;
use serde_json_lenient::Value;
use std::{
    io::{self, BufRead, BufReader, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc::{self, SyncSender},
    thread,
    time::Duration,
};

pub const LIMIT: usize = 200;
pub struct Preview {
    pub revision: u64,
    pub index: usize,
    pub rows: Vec<(u64, String)>,
}
pub struct PreviewRequest {
    pub revision: u64,
    pub index: usize,
    pub path: PathBuf,
    pub line: u64,
}

fn excerpt(path: &Path, line: u64) -> io::Result<Vec<(u64, String)>> {
    const MAX: u64 = 512 * 1024;
    if !path.is_file() {
        return Err(io::Error::other(tr("Archivo no disponible")));
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(MAX)
        .read_to_end(&mut bytes)?;
    if bytes.contains(&0) {
        return Err(io::Error::other(tr("Archivo binario")));
    }
    let start = line.saturating_sub(5) as usize;
    let text = String::from_utf8_lossy(&bytes);
    let rows: Vec<_> = text
        .lines()
        .enumerate()
        .skip(start)
        .take(20)
        .map(|(i, s)| {
            (
                i as u64 + 1,
                s.chars()
                    .take(512)
                    .map(|c| if c.is_control() { ' ' } else { c })
                    .collect(),
            )
        })
        .collect();
    if line > 0 && !rows.iter().any(|(n, _)| *n == line) {
        return Err(io::Error::other(tr("Fuera de los primeros 512 KiB")));
    }
    Ok(rows)
}

pub fn previews(tx: SyncSender<Message>) -> mpsc::Sender<PreviewRequest> {
    let (send, rx) = mpsc::channel::<PreviewRequest>();
    thread::spawn(move || {
        while let Ok(mut req) = rx.recv() {
            while let Ok(next) = rx.try_recv() {
                req = next;
            }
            let rows = excerpt(&req.path, req.line).unwrap_or_else(|e| vec![(0, e.to_string())]);
            if tx
                .send(Message::Preview(Preview {
                    revision: req.revision,
                    index: req.index,
                    rows,
                }))
                .is_err()
            {
                break;
            }
        }
    });
    send
}

pub struct Hit {
    pub path: PathBuf,
    pub line: u64,
    pub column: u64,
    pub matched_text: String,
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
    let first = &data["submatches"][0];
    let column = first["start"].as_u64()?;
    let matched_text = first["match"]["text"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let text = data["lines"]["text"].as_str()?.trim();
    Some(Hit {
        path: root.join(path),
        line,
        column,
        matched_text,
        label: format!("{path}:{line}  {text}"),
    })
}

fn search(root: &Path, q: &Query) -> io::Result<Vec<Hit>> {
    let mut cmd = Command::new(crate::core::platform::tools::resolve("rg")?);
    cmd.current_dir(root).args([
        "--no-config",
        "--path-separator",
        "/",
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
    let term = q.term.to_lowercase().replace('\\', "/");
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
                matched_text: String::new(),
                label: raw,
            });
        }
        if hits.len() == LIMIT {
            limit = true;
            let _ = child.kill();
            break;
        }
    }
    let status = child.wait()?;
    if !limit && !status.success() && status.code() != Some(1) {
        return Err(io::Error::other(tr("Error de ripgrep")));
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
    fn preview_centers_match_and_rejects_binaries() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("texto");
        std::fs::write(&path, "área\n".repeat(40)).unwrap();
        let result = excerpt(&path, 18).unwrap();
        assert_eq!(result.len(), 20);
        assert_eq!(result[4], (18, "área".into()));
        std::fs::write(&path, b"binary\0data").unwrap();
        assert!(excerpt(&path, 0).is_err());
        std::fs::write(&path, "x".repeat(600_000)).unwrap();
        assert_eq!(excerpt(&path, 0).unwrap()[0].1.len(), 512);
        assert!(excerpt(&path, 2).is_err());
    }
    #[test]
    fn searches_with_both_separators_and_unicode() {
        if crate::core::platform::tools::resolve("rg").is_err() {
            return;
        }
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("Mi aplicación");
        std::fs::create_dir(&dir).unwrap();
        let file = dir.join("Línea.cs");
        std::fs::write(&file, "uno\námbito").unwrap();
        for (text, term) in [
            (false, "aplicación/Línea"),
            (false, r"aplicación\Línea"),
            (true, "ámbito"),
        ] {
            let hits = search(
                tmp.path(),
                &Query {
                    id: 1,
                    text,
                    term: term.into(),
                },
            )
            .unwrap();
            assert_eq!(hits.len(), 1, "{term}");
            assert_eq!(hits[0].path, file);
            if text {
                assert_eq!(hits[0].line, 2);
            }
        }
    }
    #[test]
    fn unicode_match_uses_byte_offset() {
        let raw = r#"{"type":"match","data":{"path":{"text":"./Mi API/a.cs"},"lines":{"text":"ñx"},"line_number":7,"submatches":[{"start":2}]}}"#;
        let hit = matched(Path::new("/root"), raw).unwrap();
        assert_eq!(hit.path, Path::new("/root/Mi API/a.cs"));
        assert_eq!((hit.line, hit.column), (7, 2));
    }
}
