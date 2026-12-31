//! Read-only GitHub browser. Only an explicit user action starts gh.
use crate::{event::Message, tools, ui};
use crossterm::event::{Event, KeyCode as Key, KeyEventKind, MouseButton, MouseEventKind as Mouse};
use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Clear, Paragraph, Wrap},
};
use serde_json_lenient::Value;
use std::{
    path::Path,
    process::{Command, Stdio},
    sync::mpsc::SyncSender,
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
    fn args(self) -> (&'static str, &'static str) {
        match self {
            Self::Issues => ("issue", "open"),
            Self::AllIssues => ("issue", "all"),
            Self::Pulls => ("pr", "open"),
            Self::AllPulls => ("pr", "all"),
        }
    }
}

pub struct Item {
    label: String,
    detail: String,
}

fn clean(s: &str) -> String {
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
                .unwrap_or("Sin descripción");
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
    let exe = tools::resolve("gh").map_err(|_| "Falta GitHub CLI (gh) en PATH")?;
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
    let output = cmd.output().map_err(|_| "No se pudo ejecutar gh")?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        return Err(if error.contains("auth login") || error.contains("401") {
            "Inicia sesión con gh auth login"
        } else if error.contains("remote") || error.contains("git repository") {
            "Revisa el remoto de GitHub del proyecto"
        } else {
            "Error de gh. Revisa la red, el remoto y gh auth status"
        }
        .into());
    }
    parse(&output.stdout).ok_or_else(|| "Respuesta de gh inválida".into())
}

#[derive(Default)]
pub struct Browser {
    view: Option<View>,
    generation: u64,
    items: Vec<Item>,
    message: String,
    loading: bool,
    search: String,
    editing: Option<String>,
    selected: usize,
    scroll: Option<u16>,
    rows: Rect,
    start: usize,
}

impl Browser {
    pub fn active(&self) -> bool {
        self.view.is_some()
    }

    pub fn open(&mut self, view: View, root: &Path, tx: &SyncSender<Message>) {
        self.search.clear();
        self.load(view, root, tx);
    }

    fn load(&mut self, view: View, root: &Path, tx: &SyncSender<Message>) {
        self.view = Some(view);
        self.generation += 1;
        let id = self.generation;
        self.items.clear();
        self.selected = 0;
        self.scroll = None;
        self.loading = true;
        self.message = "Consultando GitHub…".into();
        let (tx, root, search) = (tx.clone(), root.to_owned(), self.search.clone());
        thread::spawn(move || {
            let _ = tx.send(Message::Github(id, fetch(&root, view, &search)));
        });
    }

    pub fn result(&mut self, id: u64, result: Result<Vec<Item>, String>) {
        if !self.active() || id != self.generation {
            return;
        }
        self.loading = false;
        match result {
            Ok(items) => {
                self.items = items;
                self.message = "Sin resultados".into();
            }
            Err(e) => self.message = e,
        }
    }

    pub fn handle(&mut self, event: Event, root: &Path, tx: &SyncSender<Message>) {
        let Some(view) = self.view else { return };
        let key = match event {
            Event::Key(k) if k.kind != KeyEventKind::Release => k.code,
            Event::Paste(s) if self.editing.is_some() => {
                if let Some(q) = &mut self.editing {
                    q.push_str(&clean(&s).replace('\n', " "));
                }
                return;
            }
            Event::Mouse(m) if self.editing.is_none() => match m.kind {
                Mouse::ScrollDown => Key::Down,
                Mouse::ScrollUp => Key::Up,
                Mouse::Down(MouseButton::Left)
                    if self.scroll.is_none() && self.rows.contains((m.column, m.row).into()) =>
                {
                    let i = self.start + usize::from(m.row - self.rows.y);
                    if i >= self.items.len() {
                        return;
                    }
                    self.selected = i;
                    Key::Enter
                }
                _ => return,
            },
            _ => return,
        };
        if let Some(q) = &mut self.editing {
            match key {
                Key::Esc => self.editing = None,
                Key::Enter => {
                    self.search = self.editing.take().unwrap().trim().into();
                    self.load(view, root, tx);
                }
                Key::Backspace => {
                    q.pop();
                }
                Key::Char(c) if !c.is_control() => q.push(c),
                _ => {}
            }
        } else if let Some(offset) = &mut self.scroll {
            match key {
                Key::Esc | Key::Backspace => self.scroll = None,
                Key::Up | Key::Char('k') => *offset = offset.saturating_sub(1),
                Key::Down | Key::Char('j') => *offset = offset.saturating_add(1),
                _ => {}
            }
        } else {
            match key {
                Key::Esc => self.view = None,
                Key::Char('/') => self.editing = Some(self.search.clone()),
                Key::Char('r') if !self.loading => self.load(view, root, tx),
                Key::Up | Key::Char('k') => self.selected = self.selected.saturating_sub(1),
                Key::Down | Key::Char('j') if self.selected + 1 < self.items.len() => {
                    self.selected += 1
                }
                Key::Enter if !self.items.is_empty() => self.scroll = Some(0),
                _ => {}
            }
        }
    }

    pub fn render(&mut self, f: &mut Frame) {
        let Some(view) = self.view else { return };
        let area = f.area();
        let w = area.width.min(100);
        let h = area.height.saturating_sub(1).min(28);
        let rect = Rect::new((area.width - w) / 2, (area.height - h) / 2, w, h);
        let (kind, state) = view.args();
        let title = format!(
            " GitHub · {} · {} ",
            if kind == "pr" {
                "Pull requests"
            } else {
                "Issues"
            },
            if state == "open" { "Abiertos" } else { "Todos" }
        );
        let footer = if self.scroll.is_some() {
            " ↑↓ leer · Esc volver "
        } else if self.editing.is_some() {
            " Enter buscar · Esc cancelar "
        } else {
            " Enter ver · / buscar · r recargar · Esc salir "
        };
        let block = ui::popup(&title).title_bottom(footer);
        let mut inner = block.inner(rect);
        f.render_widget(Clear, rect);
        f.render_widget(block, rect);
        if inner.is_empty() {
            return;
        }
        if let Some(offset) = &mut self.scroll {
            let detail = Paragraph::new(self.items[self.selected].detail.as_str())
                .wrap(Wrap { trim: false });
            let max = detail
                .line_count(inner.width)
                .saturating_sub(inner.height as usize);
            *offset = (*offset).min(max.min(u16::MAX as usize) as u16);
            f.render_widget(detail.scroll((*offset, 0)), inner);
            return;
        }
        let label = if let Some(q) = &self.editing {
            ui::input_line(" Buscar  ", q, inner.width)
        } else {
            format!(" Resultados: {}  {}", self.items.len(), self.search)
        };
        f.render_widget(
            Paragraph::new(label).style(ui::theme().section),
            Rect::new(inner.x, inner.y, inner.width, 1),
        );
        inner.y += 1;
        inner.height -= 1;
        self.rows = inner;
        if self.items.is_empty() {
            f.render_widget(
                Paragraph::new(self.message.as_str()).wrap(Wrap { trim: true }),
                inner,
            );
            return;
        }
        self.start = (self.selected + 1).saturating_sub(inner.height as usize);
        for (i, item) in self
            .items
            .iter()
            .enumerate()
            .skip(self.start)
            .take(inner.height as usize)
        {
            ui::row(
                f,
                Rect::new(inner.x, inner.y + (i - self.start) as u16, inner.width, 1),
                &item.label,
                ui::theme().panel,
                i == self.selected,
            );
        }
    }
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
    #[test]
    fn ignore_stale_and_closed_queries() {
        let mut browser = Browser {
            view: Some(View::Issues),
            generation: 2,
            ..Default::default()
        };
        browser.result(1, Err("old".into()));
        assert!(browser.message.is_empty());
        browser.view = None;
        browser.result(2, Err("closed".into()));
        assert!(browser.message.is_empty());
    }
}
