use crate::i18n::tr;
use crate::{
    config::{read_state, save, state_path},
    core::dotnet::{self, Catalog, Kind, Selection, runner},
    core::workspace::{Workspace, name},
    event::Message,
    ui,
};
use crossterm::event::{Event, KeyCode as Key, KeyEventKind, MouseButton, MouseEventKind as Mouse};
use ratatui::{
    Frame,
    layout::Rect,
    text::Span,
    widgets::{Clear, List, ListItem, ListState},
};
use std::{path::PathBuf, sync::mpsc::SyncSender};

#[derive(Clone, Copy)]
enum Action {
    Solution(usize),
    Project(usize),
    Profile(usize),
    Config,
    Close,
}

pub struct Selector {
    ws: Workspace,
    solution: Option<usize>,
    state: Option<PathBuf>,
    catalog: Catalog,
    selected: Selection,
    tx: SyncSender<Message>,
    open: bool,
    busy: bool,
    list: ListState,
    bounds: Rect,
    confirm: Option<usize>,
}

impl Selector {
    pub fn tree_data(&self) -> (Option<String>, Vec<PathBuf>) {
        (
            self.solution
                .map(|i| name(&self.ws.solutions[i]).to_owned()),
            self.catalog
                .projects
                .iter()
                .map(|p| p.path.clone())
                .collect(),
        )
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    pub fn task(&self, action: runner::Action) -> Result<runner::Task, &'static str> {
        if self.busy {
            return Err(tr("Espera a que termine la consulta de .NET"));
        }
        let app = self.selected.app.map(|i| &self.catalog.projects[i]);
        let build = action == runner::Action::Build;
        let solution = self.solution.map(|i| &self.ws.solutions[i]);
        let target = if build {
            solution
                .or_else(|| app.map(|p| &p.path))
                .or_else(|| self.ws.local.first())
        } else {
            app.map(|p| &p.path)
        }
        .ok_or(tr("Elige un proyecto .NET en F2"))?;
        Ok(runner::Task {
            target: target.clone(),
            configuration: self.selected.config(),
            profile: app
                .and_then(|p| p.profiles.get(self.selected.profile))
                .cloned(),
            action,
        })
    }
    pub fn new(ws: Workspace, tx: SyncSender<Message>) -> Self {
        let count = ws.solutions.len();
        let mut menu = Self {
            ws,
            solution: None,
            state: None,
            catalog: Catalog {
                projects: vec![],
                notice: String::new(),
            },
            selected: Selection::default(),
            tx,
            open: count > 1,
            busy: false,
            list: ListState::default().with_selected(Some(0)),
            bounds: Rect::default(),
            confirm: None,
        };
        if count == 1 || count == 0 && !menu.ws.local.is_empty() {
            menu.load((count == 1).then_some(0));
        }
        menu
    }
    fn load(&mut self, index: Option<usize>) {
        self.solution = index;
        let sln = index.map(|i| self.ws.solutions[i].clone());
        self.state = state_path(sln.as_deref().unwrap_or(&self.ws.root));
        self.busy = true;
        dotnet::load_catalog(&self.ws, sln, self.tx.clone());
    }
    pub fn loaded(&mut self, catalog: Catalog) {
        self.busy = false;
        self.catalog = catalog;
        self.selected =
            Selection::restore(&self.catalog.projects, &read_state(self.state.as_deref()));
        self.list = ListState::default().with_selected(Some(
            self.ws.solutions.len() + self.selected.app.unwrap_or(0),
        ));
    }
    pub fn evaluated(&mut self, index: usize, kind: Option<Kind>) {
        self.busy = false;
        if let Some(kind) = kind {
            let data = self.selected.data(&self.catalog.projects);
            self.catalog.projects[index].set_evaluation(self.selected.release, kind);
            self.selected = Selection::restore(&self.catalog.projects, &data);
            self.catalog.notice = tr("Tipo evaluado por MSBuild").into();
        } else {
            self.catalog.notice = tr("MSBuild no pudo determinar el tipo").into();
        }
    }
    fn rows(&self) -> Vec<(Action, String)> {
        let mut rows = vec![];
        let mark = |active| if active { "●" } else { " " };
        for (i, path) in self.ws.solutions.iter().enumerate() {
            rows.push((
                Action::Solution(i),
                format!("{} {}", mark(self.solution == Some(i)), name(path)),
            ));
        }
        if self.busy || self.solution.is_none() && !self.ws.solutions.is_empty() {
            return rows;
        }
        for (i, p) in self.catalog.projects.iter().enumerate() {
            let relative = p.path.strip_prefix(&self.ws.root).unwrap_or(&p.path);
            rows.push((
                Action::Project(i),
                format!(
                    "{} {} · {}   {}",
                    mark(self.selected.app == Some(i)),
                    p.title(),
                    p.kind.label(),
                    relative.display()
                ),
            ));
        }
        if let Some(app) = self.selected.app {
            for (i, label) in self.catalog.projects[app].profiles.iter().enumerate() {
                rows.push((
                    Action::Profile(i),
                    tr_format!(
                        "{} Perfil   {}",
                        "{} Profile   {}",
                        mark(i == self.selected.profile),
                        label
                    ),
                ));
            }
        }
        if !self.catalog.projects.is_empty() {
            rows.push((
                Action::Config,
                tr_format!(
                    "  Configuración   {} ⇄",
                    "  Configuration   {} ⇄",
                    self.selected.config()
                ),
            ));
        }
        rows.push((Action::Close, tr("  Volver al editor").into()));
        rows
    }
    fn activate(&mut self, action: Action) {
        match action {
            Action::Solution(i) => {
                self.load(Some(i));
                return;
            }
            Action::Project(i) => {
                if self.catalog.projects[i].kind != Kind::App {
                    return;
                }
                if self.selected.app != Some(i) {
                    self.selected.app = Some(i);
                    self.selected.profile = 0;
                }
            }
            Action::Profile(i) => self.selected.profile = i,
            Action::Config => {
                self.selected.release = !self.selected.release;
                let data = self.selected.data(&self.catalog.projects);
                for p in &mut self.catalog.projects {
                    p.apply_configuration(self.selected.release);
                }
                self.selected = Selection::restore(&self.catalog.projects, &data);
                self.list.select(Some(self.rows().len() - 2));
            }
            Action::Close => {
                self.open = false;
                return;
            }
        }
        let data = self.selected.data(&self.catalog.projects);
        if !self
            .state
            .as_deref()
            .is_some_and(|path| save(path, &data).is_ok())
        {
            self.catalog.notice = tr("No se pudo guardar la selección").into();
        }
    }
    pub fn handle(&mut self, event: &Event, height: u16) -> bool {
        if matches!(event, Event::Resize(..)) {
            return false;
        }
        let key = match event {
            Event::Key(k) if k.kind != KeyEventKind::Release => Some(k.code),
            _ => None,
        };
        let mouse = match event {
            Event::Mouse(m) => Some(m),
            _ => None,
        };
        if key == Some(Key::F(2)) {
            self.open = !self.open;
            self.confirm = None;
            return true;
        }
        if !self.open {
            return mouse.is_some_and(|m| m.row >= height.saturating_sub(1));
        }
        if let Some(i) = self.confirm {
            if key == Some(Key::Char('s')) {
                let path = self.catalog.projects[i].path.clone();
                let config = self.selected.config();
                self.busy = true;
                dotnet::evaluate_project(i, path, config, self.tx.clone());
            }
            if key.is_some() {
                self.confirm = None;
            }
            return true;
        }
        if key == Some(Key::Esc) {
            self.open = false;
            return true;
        }
        if self.busy {
            return true;
        }
        let rows = self.rows();
        let index = self.list.selected().unwrap_or_default();
        let mut next = index;
        let mut activate = false;
        match (key, mouse.map(|m| m.kind)) {
            (Some(Key::Up | Key::Char('k')), _) | (_, Some(Mouse::ScrollUp)) => {
                next = index.saturating_sub(1)
            }
            (Some(Key::Down | Key::Char('j')), _) | (_, Some(Mouse::ScrollDown)) => {
                next = (index + 1).min(rows.len() - 1)
            }
            (Some(Key::Enter), _) => activate = true,
            (Some(Key::Char('e')), _) => {
                if let Some((Action::Project(i), _)) = rows.get(index)
                    && self.catalog.projects[*i].kind != Kind::Frontend
                {
                    self.confirm = Some(*i);
                }
            }
            (_, Some(Mouse::Down(MouseButton::Left))) => {
                let m = mouse.unwrap();
                if self.bounds.contains((m.column, m.row).into()) {
                    next = self.list.offset() + usize::from(m.row - self.bounds.y);
                    activate = next < rows.len();
                }
            }
            _ => {}
        }
        if next < rows.len() {
            self.list.select(Some(next));
        }
        if activate {
            self.activate(rows[next].0);
        }
        true
    }
    pub fn destination(&self) -> String {
        if self.busy {
            return tr("Consultando .NET…").into();
        }
        if let Some(i) = self.selected.app {
            let p = &self.catalog.projects[i];
            let profile = p
                .profiles
                .get(self.selected.profile)
                .map_or(tr("Sin perfil"), String::as_str);
            format!("{} / {} / {}", p.title(), profile, self.selected.config())
        } else {
            tr("Proyectos").into()
        }
    }
    pub fn framework(&self) -> Option<&str> {
        let projects = &self.catalog.projects;
        let index = self
            .selected
            .app
            .or_else(|| (projects.len() == 1).then_some(0))?;
        projects.get(index)?.framework.as_deref()
    }
    pub fn solution_label(&self) -> String {
        let mut label = self
            .solution
            .map(|i| name(&self.ws.solutions[i]))
            .unwrap_or_default()
            .to_owned();
        if !self.catalog.notice.is_empty() {
            label.insert_str(0, "⚠ ");
        }
        label
    }
    pub fn render(&mut self, frame: &mut Frame, cursor: Option<(u16, u16)>) {
        let area = frame.area();
        if area.height == 0 {
            return;
        }
        if !self.open {
            if let Some(pos) = cursor
                && pos.0 < area.width
                && pos.1 < area.height - 1
            {
                frame.set_cursor_position(pos);
            }
            return;
        }
        let rows = self.rows();
        let width = area.width.min(86);
        let height = area.height.saturating_sub(1).min((rows.len() + 4) as u16);
        let popup = Rect::new(
            (area.width - width) / 2,
            (area.height - 1 - height) / 2,
            width,
            height,
        );
        frame.render_widget(Clear, popup);
        let title = if self.busy {
            tr(" Consultando .NET… ")
        } else if self.solution.is_none() && !self.ws.solutions.is_empty() {
            tr(" Elegir solución ")
        } else {
            tr(" Proyecto de inicio ")
        };
        let block = ui::popup(title).title_bottom(tr(" Alt+H Ayuda "));
        let inner = block.inner(popup);
        frame.render_widget(block, popup);
        self.bounds = Rect {
            height: inner.height.saturating_sub(2),
            ..inner
        };
        if let Some(index) = self.confirm {
            let project = &self.catalog.projects[index];
            let prompt = tr_format!(
                "s evaluar · Esc cancelar\nMSBuild puede cargar código. ¿Confías en {}?",
                "s evaluate · Esc cancel\nMSBuild can load code. Do you trust {}?",
                project.path.display()
            );
            frame.render_widget(
                ratatui::widgets::Paragraph::new(prompt).wrap(Default::default()),
                inner,
            );
            return;
        }
        let selection = self
            .list
            .selected()
            .and_then(|i| rows.get(i).map(|(a, _)| *a));
        let list = List::new(rows.into_iter().map(|(_, label)| ListItem::new(label)))
            .highlight_symbol("> ")
            .highlight_style(ui::theme().selected);
        frame.render_stateful_widget(list, self.bounds, &mut self.list);
        let message =
            if self.catalog.projects.is_empty() && !self.busy && self.ws.solutions.is_empty() {
                tr("Sin proyectos .NET")
            } else {
                &self.catalog.notice
            };
        if inner.height >= 2 {
            frame.render_widget(
                Span::styled(message, ui::theme().warning),
                Rect::new(inner.x, inner.bottom() - 2, inner.width, 1),
            );
            frame.render_widget(
                Span::styled(
                    match selection {
                        Some(Action::Project(_)) => {
                            tr("Enter elegir proyecto · e evaluar · ↓ perfiles · Esc cerrar")
                        }
                        Some(Action::Profile(_)) => {
                            tr("Enter activar perfil · ↑↓ navegar · Esc volver")
                        }
                        Some(Action::Config) => tr("Enter alternar Debug y Release · Esc volver"),
                        _ => tr("Enter elegir · ↑↓ navegar · Esc volver"),
                    },
                    ui::theme().secondary,
                ),
                Rect::new(inner.x, inner.bottom() - 1, inner.width, 1),
            );
        }
    }
}
