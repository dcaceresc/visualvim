//! File operations use the editor for buffers and a new workspace for project changes.
mod native;

use crate::{
    event::Message,
    tools, ui,
    workspace::{self, Workspace},
};
use crossterm::event::{
    Event, KeyCode as Key, KeyEvent, KeyEventKind, KeyModifiers as Mods, MouseButton,
    MouseEventKind as Mouse,
};
use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Clear, Paragraph},
};
use std::{
    fs, io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc::SyncSender,
    thread,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    New,
    Project,
    Folder,
    Open,
    Save,
    SaveAs,
    SaveAll,
    Exit,
}

impl Action {
    pub fn shortcut(k: &KeyEvent) -> Option<Self> {
        let m = k.modifiers;
        let ctrl = Mods::CONTROL;
        let shifted = ctrl | Mods::SHIFT;
        match k.code {
            Key::Char('n' | 'N') if m == shifted => Some(Self::New),
            Key::Char('o' | 'O') if m == shifted => Some(Self::Project),
            Key::Char('o' | 'O') if m == (shifted | Mods::ALT) => Some(Self::Folder),
            Key::Char('o') if m == ctrl => Some(Self::Open),
            Key::Char('s') if m == ctrl => Some(Self::Save),
            Key::Char('s' | 'S') if m == shifted => Some(Self::SaveAll),
            Key::F(4) if m == Mods::ALT => Some(Self::Exit),
            _ => None,
        }
    }
    pub fn switches(self) -> bool {
        matches!(self, Self::New | Self::Project | Self::Folder)
    }
    fn title(self) -> &'static str {
        match self {
            Self::New => "Nuevo proyecto o solución",
            Self::Project => "Abrir proyecto o solución",
            Self::Folder => "Abrir carpeta",
            Self::Open => "Abrir archivo",
            Self::SaveAs => "Guardar como",
            _ => "Archivo",
        }
    }
}

const TEMPLATES: &[(&str, &str)] = &[
    ("Consola", "console"),
    ("Biblioteca", "classlib"),
    ("API web", "webapi"),
    ("Solución vacía", "sln"),
];

pub enum Request {
    Editor(&'static str, PathBuf),
    Switch(Workspace),
    Create(PathBuf, usize),
}

pub enum ResultMessage {
    Native(io::Result<Option<PathBuf>>),
    Created(io::Result<Workspace>),
}

#[derive(Default)]
pub struct Dialog {
    browser: Option<Browser>,
    waiting: Option<&'static str>,
    pub request: Option<Request>,
}

impl Dialog {
    pub fn active(&self) -> bool {
        self.browser.is_some() || self.waiting.is_some()
    }
    pub fn start(
        &mut self,
        action: Action,
        root: &Path,
        current: Option<&Path>,
        tx: &SyncSender<Message>,
    ) {
        let action = if action == Action::Save && current.is_none() {
            Action::SaveAs
        } else {
            action
        };
        let command = match action {
            Action::Save => Some("save"),
            Action::SaveAll => Some("save_all"),
            Action::Exit => Some("exit"),
            _ => None,
        };
        if let Some(cmd) = command {
            self.request = Some(Request::Editor(cmd, PathBuf::new()));
            return;
        }
        let mut dir = root;
        if action == Action::SaveAs {
            dir = current.and_then(Path::parent).unwrap_or(root);
            if let Some(mut command) = native::save(dir, current) {
                let tx = tx.clone();
                self.waiting = Some("Guardar como · Elige el destino en el gestor de archivos");
                thread::spawn(move || {
                    let result = native::choose(&mut command);
                    let _ = tx.send(Message::Files(ResultMessage::Native(result)));
                });
            }
        }
        self.browser = Some(Browser::new(action, dir));
    }
    pub fn create(&mut self, path: PathBuf, template: usize, tx: &SyncSender<Message>) {
        self.waiting = Some("Creando proyecto o solución…");
        let tx = tx.clone();
        thread::spawn(move || {
            let result = create(&path, template);
            let _ = tx.send(Message::Files(ResultMessage::Created(result)));
        });
    }
    pub fn finish(&mut self, result: ResultMessage, warning: &mut Option<String>) {
        self.waiting = None;
        match result {
            ResultMessage::Native(Ok(path)) => {
                self.browser = None;
                if let Some(path) = path {
                    self.request = Some(Request::Editor(
                        if path.exists() { "replace" } else { "save_as" },
                        path,
                    ));
                }
            }
            ResultMessage::Native(Err(_)) => {} // Desktop unavailable: keep the terminal browser.
            ResultMessage::Created(Ok(ws)) => self.request = Some(Request::Switch(ws)),
            ResultMessage::Created(Err(e)) => *warning = Some(e.to_string()),
        }
    }
    pub fn handle(&mut self, event: Event) {
        if self.waiting.is_some() {
            return;
        }
        let Some(b) = &mut self.browser else { return };
        if matches!(event,Event::Key(k) if k.code==Key::Esc && k.kind!=KeyEventKind::Release) {
            if b.replace.take().is_none() {
                self.browser = None;
            }
            return;
        }
        match b.handle(event) {
            Ok(Some(request)) => {
                self.request = Some(request);
                self.browser = None;
            }
            Ok(None) => {}
            Err(e) => b.error = e.to_string(),
        }
    }
    pub fn render(&mut self, f: &mut Frame) {
        if let Some(label) = self.waiting {
            let area = f.area();
            let w = area.width.min(66);
            let r = Rect::new(
                (area.width - w) / 2,
                area.height.saturating_sub(3) / 2,
                w,
                area.height.min(3),
            );
            f.render_widget(Clear, r);
            f.render_widget(Paragraph::new(label).block(ui::popup(" Archivo ")), r);
        } else if let Some(browser) = &mut self.browser {
            browser.render(f);
        }
    }
}

fn create(path: &Path, template: usize) -> io::Result<Workspace> {
    let exe = tools::resolve("dotnet")?;
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| io::Error::other("Nombre no válido"))?;
    if name.starts_with('-') || name.contains(['\\', '/', ':']) {
        return Err(io::Error::other("Nombre no válido"));
    }
    let kind = TEMPLATES[template].1;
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
                .unwrap_or("Error al crear el proyecto")
        )));
    }
    Workspace::folder(path)
}

struct Browser {
    action: Action,
    dir: PathBuf,
    entries: Vec<PathBuf>,
    index: Option<usize>,
    text: String,
    template: usize,
    replace: Option<PathBuf>,
    error: String,
    rows: Rect,
    first: usize,
}

impl Browser {
    fn new(action: Action, dir: &Path) -> Self {
        let mut b = Self {
            action,
            dir: dir.to_owned(),
            entries: vec![],
            index: None,
            text: String::new(),
            template: 0,
            replace: None,
            error: String::new(),
            rows: Rect::default(),
            first: 0,
        };
        if let Err(e) = b.browse(dir) {
            b.error = e.to_string();
        }
        b
    }
    fn browse(&mut self, dir: &Path) -> io::Result<()> {
        let dir = dunce::canonicalize(dir)?;
        let mut entries: Vec<_> = fs::read_dir(&dir)?
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_dir()
                    || match self.action {
                        Action::Project => workspace::solution(p) || workspace::project(p),
                        Action::Open | Action::SaveAs => p.is_file(),
                        _ => false,
                    }
            })
            .collect();
        entries.sort_by_cached_key(|p| (!p.is_dir(), workspace::name(p).to_lowercase()));
        if let Some(parent) = dir.parent() {
            entries.insert(0, parent.to_owned());
        }
        self.entries = entries;
        self.dir = dir;
        self.text.clear();
        self.index = None;
        self.first = 0;
        Ok(())
    }
    fn choose(&mut self) -> io::Result<Option<Request>> {
        if let Some(path) = self.replace.take() {
            return Ok(Some(Request::Editor("replace", path)));
        }
        let path = if let Some(i) = self.index {
            self.entries[i].clone()
        } else if self.text.is_empty() && self.action != Action::Folder {
            return Err(io::Error::other(
                "Escribe un nombre o selecciona una entrada",
            ));
        } else {
            self.dir.join(&self.text)
        };
        if self.action == Action::New && self.index.is_none() && path.exists() {
            return Err(io::Error::other(
                "Ese nombre ya existe. Elige otro o usa ↓ para explorar",
            ));
        }
        if path.is_dir() && (self.action != Action::Folder || self.index.is_some()) {
            self.browse(&path)?;
            return Ok(None);
        }
        let request = match self.action {
            Action::Folder => Request::Switch(Workspace::folder(&path)?),
            Action::Project
                if path.is_file() && (workspace::solution(&path) || workspace::project(&path)) =>
            {
                Request::Switch(Workspace::discover(&path)?)
            }
            Action::Open if path.is_file() => Request::Editor("open", path),
            Action::SaveAs if path.is_file() => {
                self.replace = Some(path);
                return Ok(None);
            }
            Action::SaveAs if !path.exists() && path.parent().is_some_and(Path::is_dir) => {
                Request::Editor("save_as", path)
            }
            Action::New if !path.exists() => Request::Create(path, self.template),
            _ => return Err(io::Error::other("Revisa la ruta y el tipo de archivo")),
        };
        Ok(Some(request))
    }
    fn handle(&mut self, event: Event) -> io::Result<Option<Request>> {
        let key = match event {
            Event::Key(k) if k.kind != KeyEventKind::Release => k.code,
            Event::Paste(s) if self.replace.is_none() => {
                self.index = None;
                self.text.extend(s.chars().filter(|c| !c.is_control()));
                return Ok(None);
            }
            Event::Mouse(m) if self.replace.is_none() => match m.kind {
                Mouse::ScrollUp => Key::Up,
                Mouse::ScrollDown => Key::Down,
                Mouse::Down(MouseButton::Left) if self.rows.contains((m.column, m.row).into()) => {
                    let i = self.first + usize::from(m.row - self.rows.y);
                    if i >= self.entries.len() {
                        return Ok(None);
                    }
                    self.index = Some(i);
                    Key::Enter
                }
                _ => return Ok(None),
            },
            _ => return Ok(None),
        };
        self.error.clear();
        if self.replace.is_some() && key != Key::Enter {
            return Ok(None);
        }
        match key {
            Key::Enter => return self.choose(),
            Key::Down if !self.entries.is_empty() => {
                self.index = Some(
                    self.index
                        .map_or(0, |i| (i + 1).min(self.entries.len() - 1)),
                )
            }
            Key::Up => self.index = self.index.and_then(|i| i.checked_sub(1)),
            Key::Home => self.index = None,
            Key::Tab if self.action == Action::New => {
                self.template = (self.template + 1) % TEMPLATES.len()
            }
            Key::Backspace if self.text.is_empty() => {
                if let Some(parent) = self.dir.clone().parent() {
                    self.browse(parent)?;
                }
            }
            Key::Backspace => {
                self.index = None;
                self.text.pop();
            }
            Key::Char(c) if !c.is_control() => {
                self.index = None;
                self.text.push(c);
            }
            _ => {}
        }
        Ok(None)
    }
    fn render(&mut self, f: &mut Frame) {
        let area = f.area();
        let w = area.width.min(84);
        let h = area.height.saturating_sub(1).min(24);
        let rect = Rect::new((area.width - w) / 2, (area.height - h) / 2, w, h);
        let title = if self.action == Action::New {
            format!(
                " {} · {} [Tab] ",
                self.action.title(),
                TEMPLATES[self.template].0
            )
        } else {
            format!(" {} ", self.action.title())
        };
        let footer = if self.action == Action::Folder {
            " Enter aquí · ↓ explorar · Esc cancelar "
        } else {
            " ↑↓ explorar · Enter aceptar · Esc cancelar "
        };
        let block = ui::popup(&title).title_bottom(footer);
        let r = block.inner(rect);
        f.render_widget(Clear, rect);
        f.render_widget(block, rect);
        if r.height < 3 {
            return;
        }
        let line = |i| Rect::new(r.x, r.y + i, r.width, 1);
        f.render_widget(
            Paragraph::new(ui::middle(&self.dir.to_string_lossy(), r.width as usize))
                .style(ui::theme().secondary),
            line(0),
        );
        let prompt = match self.action {
            Action::New | Action::SaveAs => " Nombre: ",
            Action::Folder => " Carpeta: ",
            _ => " Archivo: ",
        };
        f.render_widget(
            Paragraph::new(ui::input_line(prompt, &self.text, r.width)).style(ui::theme().section),
            line(1),
        );
        self.rows = Rect::new(r.x, r.y + 2, r.width, r.height - 3);
        self.first = (self.index.unwrap_or_default() + 1).saturating_sub(self.rows.height as usize);
        for (i, path) in self
            .entries
            .iter()
            .enumerate()
            .skip(self.first)
            .take(self.rows.height as usize)
        {
            let name = if self.dir.parent() == Some(path.as_path()) {
                ".."
            } else {
                workspace::name(path)
            };
            let label = if path.is_dir() {
                format!("{name}/")
            } else {
                name.into()
            };
            ui::row(
                f,
                line(2 + (i - self.first) as u16),
                &label,
                ui::theme().panel,
                self.index == Some(i),
            );
        }
        let message = if let Some(path) = &self.replace {
            format!("¿Reemplazar {}? Enter sí · Esc no", workspace::name(path))
        } else {
            self.error.clone()
        };
        if !message.is_empty() {
            f.render_widget(
                Paragraph::new(message).style(ui::theme().conflict),
                line(r.height - 1),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn open_folder_stays_below_parent_solution() {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("App.slnx"), "<Solution/>").unwrap();
        let sub = root.path().join("src");
        fs::create_dir(&sub).unwrap();
        let mut picker = Browser::new(Action::Folder, &sub);
        let Some(Request::Switch(ws)) = picker.choose().unwrap() else {
            panic!()
        };
        assert_eq!(ws.root, dunce::canonicalize(&sub).unwrap());
        assert!(ws.solutions.is_empty());
    }
    #[test]
    fn new_project_never_reuses_an_existing_folder() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("App")).unwrap();
        let mut picker = Browser::new(Action::New, root.path());
        picker.text = "App".into();
        assert!(picker.choose().is_err());
    }
    #[test]
    fn save_as_requires_confirmation_before_replacing() {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("saved.txt"), "original").unwrap();
        let mut picker = Browser::new(Action::SaveAs, root.path());
        picker.text = "saved.txt".into();
        assert!(picker.choose().unwrap().is_none());
        assert!(matches!(
            picker.choose().unwrap(),
            Some(Request::Editor("replace", _))
        ));
    }
}
