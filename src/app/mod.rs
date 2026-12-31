//! One application state and message queue per workspace.
use crate::i18n::tr;
mod input;
mod render;
mod rpc;
pub mod tasks;

use crate::{
    app::tasks::{Effect, Tasks},
    config,
    core::nvim::Nvim,
    core::workspace::Workspace,
    event::{self, Message, pointer},
    ui::lazygit::Lazygit,
    ui::{
        Focus, bars,
        dialogs::{files, github, guide, recovery, selector, settings},
        editor::{codemap, grid, navigation, symbols},
        layout, theme,
    },
};
use ratatui::{DefaultTerminal, layout::Rect};
use serde_json_lenient::Value as Json;
use std::{io, path::PathBuf, sync::mpsc};

struct App {
    root: PathBuf,
    tx: event::Sender,
    editor: Nvim,
    prefs: Json,
    session: Json,
    session_path: Option<PathBuf>,
    next_workspace: Option<Workspace>,
    saving_all: bool,
    guide: guide::Guide,
    nav: navigation::Navigation,
    recovery: recovery::Recovery,
    options: settings::Dialog,
    codemap: codemap::CodeMap,
    symbols: symbols::Symbols,
    selector: selector::Selector,
    files: files::Dialog,
    tasks: Tasks,
    panels: layout::Panels,
    bars: bars::Bars,
    document: Option<bars::Document>,
    menu: bars::Menu,
    github: github::Browser,
    lazygit: Lazygit,
    pointer: pointer::Pointer,
    picker: theme::Picker,
    grid: grid::Grid,
    dimensions: (u16, u16),
    editor_size: Rect,
}

enum Update {
    Idle,
    Draw,
    Exit,
}

pub fn run(
    mut ws: Workspace,
    keyboard: &event::Keyboard,
    terminal: &mut DefaultTerminal,
) -> io::Result<()> {
    loop {
        let (tx, rx) = mpsc::sync_channel(128);
        let size = terminal.size()?;
        let mut app = App::new(ws, tx, (size.width, size.height))?;
        keyboard
            .send(app.tx.clone())
            .map_err(|_| io::Error::other(tr("Entrada de terminal cerrada")))?;
        loop {
            let message = event::next(&rx, app.tasks.runner.active())?;
            let dirty = app.tasks.runner.poll();
            let was_lazygit = app.lazygit.active();
            match app.update(message, dirty)? {
                Update::Exit => break,
                Update::Idle => continue,
                Update::Draw => {
                    app.process_files()?;
                    app.sync_debugger()?;
                    app.draw(terminal, was_lazygit)?;
                }
            }
        }
        let Some(next) = app.next_workspace.take() else {
            return Ok(());
        };
        ws = next;
    }
}

impl App {
    fn new(ws: Workspace, tx: event::Sender, dimensions: (u16, u16)) -> io::Result<Self> {
        let prefs = config::preferences::load();
        crate::i18n::set_language(&prefs["language"]);
        let mut editor = Nvim::start(tx.clone(), theme::editor_config(), &ws, &prefs)?;
        let mut guide = guide::Guide::new(ws.root.clone(), ws.file.is_none(), tx.clone());
        guide.refresh_git();
        let mut nav = navigation::Navigation::new(ws.root.clone(), tx.clone());
        let root = ws.root.clone();
        let recovery = recovery::Recovery::new(&ws.root, prefs["recovery"] == true);
        let session_path = config::session_path(&ws.root);
        let session = config::read_session(
            session_path.as_deref().filter(|_| prefs["session"] == true),
            &ws.root,
        );
        let selector = selector::Selector::new(ws, tx.clone());
        let tasks = Tasks::new();
        if prefs["panels"] == true {
            nav.tree.visible = session["tree"] != false;
        }
        let panels = layout::Panels::load();
        let editor_size = nav.layout(dimensions, panels.view(dimensions, &nav.tree, &tasks));
        let mut menu = bars::Menu::default();
        menu.lazygit_issue = Some(tr("Lazygit · Consultando Git…"));

        editor.attach(editor_size.width, editor_size.height)?;
        Ok(Self {
            root,
            tx,
            editor,
            prefs,
            session,
            session_path,
            next_workspace: None,
            saving_all: false,
            guide,
            nav,
            recovery,
            options: settings::Dialog::default(),
            codemap: codemap::CodeMap::default(),
            symbols: symbols::Symbols::default(),
            selector,
            files: files::Dialog::default(),
            tasks,
            panels,
            bars: bars::Bars::default(),
            document: None,
            menu,
            github: github::Browser::default(),
            lazygit: Lazygit::default(),
            pointer: pointer::Pointer::default(),
            picker: theme::Picker::default(),
            grid: grid::Grid::default(),
            dimensions,
            editor_size,
        })
    }

    fn active_focus(&self) -> Focus {
        if self.selector.is_open() {
            Focus::Projects
        } else if self.tasks.modal() {
            Focus::Tasks
        } else {
            self.nav.focus().unwrap_or_else(|| self.tasks.panel_focus())
        }
    }

    fn focus(&self) -> Focus {
        if self.files.active() {
            Focus::File
        } else if self.github.active() {
            Focus::Github
        } else if self.menu.open() {
            Focus::Menu
        } else if self.symbols.open() {
            Focus::Symbols
        } else if self.options.open() {
            Focus::Options
        } else if self.picker.is_open() {
            Focus::Theme
        } else {
            self.guide.page().unwrap_or_else(|| self.active_focus())
        }
    }

    fn update(&mut self, message: Message, dirty: bool) -> io::Result<Update> {
        match message {
            Message::Tick if !dirty => return Ok(Update::Idle),
            Message::Tick => {}
            Message::Input(event) => return self.input(event?, dirty),
            Message::Rpc(msg) => return self.rpc(msg, dirty),
            Message::End(reason) => {
                self.editor.finish(reason)?;
                self.recovery.store.clean()?;
                return Ok(Update::Exit);
            }
            Message::Shell(id, msg) => {
                if !self.tasks.view.shell.update(id, msg) && !dirty {
                    return Ok(Update::Idle);
                }
            }
            Message::Files(result) => self.files.finish(result, &mut self.nav.warning),
            Message::Github(id, result) => self.github.result(id, result),
            Message::Git(id, rows, issue) => {
                self.guide.result(id, rows);
                self.menu.lazygit_issue = issue;
            }
            Message::Lazygit(id, msg) => match self.lazygit.update(id, msg) {
                Ok(false) if !dirty => return Ok(Update::Idle),
                Err(e) => {
                    self.nav.warning = Some(format!("Lazygit: {e}"));
                    self.lazygit.close();
                }
                _ => {}
            },
            Message::Loaded(catalog) => {
                self.selector.loaded(catalog);
                let (name, projects) = self.selector.tree_data();
                self.nav.tree.catalog(name, projects);
            }
            Message::Preview(p) => self.nav.preview(p),
            Message::Results(results) => {
                if let Some(Effect::Lua(id, code, args)) = self.nav.results(results) {
                    self.nav.tree.focus = false;
                    self.tasks.release_focus();
                    self.editor.lua(Some(id), code, args)?;
                }
            }
            Message::Evaluated(i, kind) => self.selector.evaluated(i, kind),
        }
        Ok(Update::Draw)
    }
}
