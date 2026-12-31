mod bars;
mod codemap;
mod config;
mod dap;
mod files;
mod github;
mod grid;
mod guide;
mod input;
mod layout;
mod navigation;
mod platform;
mod pointer;
mod recovery;
mod runner;
mod search;
mod selector;
mod settings;
mod shell;
mod symbols;
mod tasks;
mod theme;
mod tools;
mod tree;
mod ui;
mod workspace;

use tasks::{Effect, Tasks};
use ui::Focus;
use workspace::{Catalog, Kind, Workspace};

use crossterm::{
    event::{
        self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
        Event,
    },
    execute,
};

use rmpv::Value;
use std::{
    io::{self, BufReader},
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread,
};

enum Message {
    Rpc(Value),
    Shell(u64, Value),
    Lazygit(u64, Value),
    Input(io::Result<Event>),
    Files(files::ResultMessage),
    End(String),
    Loaded(Catalog),
    Results(search::Results),
    Preview(search::Preview),
    Github(u64, Result<Vec<github::Item>, String>),
    Git(u64, Option<String>, Option<&'static str>),
    Evaluated(usize, Option<Kind>),
}

fn start(ws: &Workspace, prefs: &serde_json_lenient::Value) -> io::Result<Child> {
    let mut cmd = Command::new(tools::resolve("nvim")?);
    if let Ok(server) = tools::resolve("roslyn-language-server") {
        cmd.env("VISUALVIM_ROSLYN", server);
    } else {
        cmd.env_remove("VISUALVIM_ROSLYN");
    }
    cmd.args([
        "--embed",
        "--clean",
        "-i",
        "NONE",
        "-u",
        concat!(env!("CARGO_MANIFEST_DIR"), "/assets/nvim/init.lua"),
    ])
    .env("NVIM_APPNAME", config::APP_NAME)
    .env("VISUALVIM_UI", "1")
    .env("VISUALVIM_OPTIONS", prefs.to_string())
    .env("VISUALVIM_COLORS", theme::editor_config())
    .stdin(Stdio::piped())
    .stdout(Stdio::piped());
    cmd.current_dir(&ws.root);
    if let Some(path) = &ws.file {
        cmd.arg("--").arg(path);
    }
    cmd.spawn()
}

fn active_focus(
    selector: &selector::Selector,
    nav: &navigation::Navigation,
    tasks: &Tasks,
) -> Focus {
    if selector.is_open() {
        Focus::Projects
    } else if tasks.modal() {
        Focus::Tasks
    } else {
        nav.focus().unwrap_or_else(|| tasks.panel_focus())
    }
}

fn keyboard() -> io::Result<mpsc::Sender<mpsc::SyncSender<Message>>> {
    let closing = platform::watch_close()?;
    let (input, channel) = mpsc::channel::<mpsc::SyncSender<Message>>();
    let mut previous = crossterm::terminal::size()?;
    thread::spawn(move || {
        let Ok(mut keyboard) = channel.recv() else {
            return;
        };
        loop {
            if closing() {
                let _ = keyboard.send(Message::Input(Err(io::Error::new(
                    io::ErrorKind::Interrupted,
                    "Cierre de terminal",
                ))));
                break;
            }
            // Some PTYs change size without delivering a usable resize event.
            let event = match event::poll(std::time::Duration::from_millis(200)) {
                Ok(true) => event::read(),
                Ok(false) => match crossterm::terminal::size() {
                    Ok(size) if size != previous => Ok(Event::Resize(size.0, size.1)),
                    _ => continue,
                },
                Err(e) => Err(e),
            };
            if let Ok(Event::Resize(w, h)) = event {
                previous = (w, h);
            }
            let failed = event.is_err();
            // Each workspace owns its RPC channel. Only one thread reads terminal events.
            for next in channel.try_iter() {
                keyboard = next;
            }
            let _ = keyboard.send(Message::Input(event));
            if failed {
                break;
            }
        }
    });
    Ok(input)
}

fn run(
    input: &mpsc::Sender<mpsc::SyncSender<Message>>,
    ws: Workspace,
    mut prefs: serde_json_lenient::Value,
    child: &mut Child,
    terminal: &mut ratatui::DefaultTerminal,
) -> io::Result<Option<Workspace>> {
    let mut writer = child.stdin.take().unwrap();
    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let (tx, rx) = mpsc::sync_channel(128);
    let mut guide = guide::Guide::new(ws.root.clone(), ws.file.is_none(), tx.clone());
    guide.refresh_git();
    let mut nav = navigation::Navigation::new(ws.root.clone(), tx.clone());
    let shell_root = ws.root.clone();
    let shell_tx = tx.clone();
    let mut recovery = recovery::Recovery::new(&ws.root, prefs["recovery"] == true);
    let mut options = settings::Dialog::default();
    let mut codemap = codemap::CodeMap::default();
    let mut symbols = symbols::Symbols::default();
    let session_path = config::session_path(&ws.root);
    let session = config::read_session(
        session_path.as_deref().filter(|_| prefs["session"] == true),
        &ws.root,
    );
    let mut selector = selector::Selector::new(ws, tx.clone());
    input
        .send(tx.clone())
        .map_err(|_| io::Error::other("Entrada de terminal cerrada"))?;
    let mut files = files::Dialog::default();
    let mut next_workspace = None;
    let mut saving_all = false;
    const DOCUMENT: u64 = 30;
    const CLOSING: u64 = 31;
    thread::spawn(move || {
        loop {
            match rmpv::decode::read_value(&mut reader) {
                Ok(msg) => {
                    if tx.send(Message::Rpc(msg)).is_err() {
                        break;
                    }
                }
                Err(e) => {
                    let _ = tx.send(Message::End(e.to_string()));
                    break;
                }
            }
        }
    });

    let mut send = |id: Option<u64>, method: &str, params: Vec<Value>| {
        let msg = match id {
            Some(id) => Value::Array(vec![
                0.into(),
                id.into(),
                method.into(),
                Value::Array(params),
            ]),
            None => Value::Array(vec![2.into(), method.into(), Value::Array(params)]),
        };
        rmpv::encode::write_value(&mut writer, &msg).map_err(io::Error::other)
    };
    let size = terminal.size()?;
    let mut dimensions = (size.width, size.height);
    let mut tasks = Tasks::new();
    if prefs["panels"] == true {
        nav.tree.visible = session["tree"] != false;
    }
    let mut panels = layout::Panels::load();
    let mut editor_size = nav.layout(dimensions, panels.view(dimensions, &nav.tree, &tasks));
    let mut bars = bars::Bars::default();
    let mut document = None;
    let mut menu = bars::Menu::default();
    menu.lazygit_issue = Some("Lazygit · Consultando Git…");
    let mut github = github::Browser::default();
    let mut lazygit = shell::Lazygit::default();
    let mut pointer = pointer::Pointer::default();
    let mut picker = theme::Picker::default();
    let attach_options = Value::Map(vec![
        ("rgb".into(), true.into()),
        ("ext_linegrid".into(), true.into()),
    ]);
    send(
        None,
        "nvim_ui_attach",
        vec![
            editor_size.width.max(1).into(),
            editor_size.height.max(1).into(),
            attach_options,
        ],
    )?;
    let mut grid = grid::Grid::default();
    loop {
        let message = if tasks.runner.active() {
            match rx.recv_timeout(std::time::Duration::from_millis(40)) {
                Ok(m) => Some(m),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(_) => break,
            }
        } else {
            rx.recv().ok()
        };
        let dirty = tasks.runner.poll();
        let was_lazygit = lazygit.active();
        if let Some(message) = message {
            match message {
                Message::Shell(id, msg) => {
                    if !tasks.shell.update(id, msg) && !dirty {
                        continue;
                    }
                }
                Message::Files(result) => files.finish(result, &mut nav.warning),
                Message::Input(Ok(event))
                    if files.active() && !matches!(event, Event::Resize(..)) =>
                {
                    files.handle(event);
                }
                Message::Input(Ok(_)) if next_workspace.is_some() => continue,
                Message::Github(id, result) => github.result(id, result),
                Message::Input(Ok(event))
                    if github.active() && !matches!(event, Event::Resize(..)) =>
                {
                    github.handle(event, &shell_root, &shell_tx);
                }
                Message::Git(id, rows, issue) => {
                    guide.result(id, rows);
                    menu.lazygit_issue = issue;
                }
                Message::Lazygit(id, msg) => match lazygit.update(id, msg) {
                    Ok(false) if !dirty => continue,
                    Err(e) => {
                        nav.warning = Some(format!("Lazygit: {e}"));
                        lazygit.close();
                    }
                    _ => {}
                },
                Message::Input(Ok(event)) if lazygit.active() => {
                    if !matches!(event, Event::Resize(..)) {
                        if let Err(e) = lazygit.input(event) {
                            nav.warning = Some(format!("Lazygit: {e}"));
                            lazygit.close();
                        } else if !dirty {
                            continue;
                        }
                    }
                }
                Message::Loaded(catalog) => {
                    selector.loaded(catalog);
                    let (name, projects) = selector.tree_data();
                    nav.tree.catalog(name, projects);
                }
                Message::Preview(p) => nav.preview(p),
                Message::Results(results) => {
                    if let Some(Effect::Lua(id, code, args)) = nav.results(results) {
                        nav.tree.focus = false;
                        tasks.release_focus();
                        send(
                            Some(id),
                            "nvim_exec_lua",
                            vec![code.into(), Value::Array(args)],
                        )?;
                    }
                }
                Message::Evaluated(i, kind) => selector.evaluated(i, kind),
                Message::Input(Ok(event))
                    if recovery.open() && !matches!(event, Event::Resize(..)) =>
                {
                    if let Some(raw) = recovery.handle(event) {
                        send(
                            Some(recovery::RESTORE),
                            "nvim_exec_lua",
                            vec![
                                "return VisualVimRecover(...)".into(),
                                Value::Array(vec![raw.into()]),
                            ],
                        )?;
                    }
                }
                Message::Input(event) => {
                    let mut event = event?;
                    if let Some(keys) = codemap.handle(&event) {
                        if !keys.is_empty() {
                            nav.tree.focus = false;
                            tasks.release_focus();
                            send(None, "nvim_input", vec![keys.into()])?;
                        }
                        continue;
                    }
                    let was_captured = guide.welcome || nav.focus().is_some() || tasks.captures();
                    let before = (pointer.visual(), panels.highlight());
                    let resizing = !symbols.open()
                        && !options.open()
                        && panels.handle(&event, &mut nav.warning);
                    let outcome = if resizing {
                        pointer::Outcome::Consume
                    } else {
                        pointer.handle(&event, tasks.runner.session())
                    };
                    let was_open = menu.open();
                    let outcome = if !picker.is_open()
                        && !options.open()
                        && !symbols.open()
                        && guide.page().is_none()
                        && !active_focus(&selector, &nav, &tasks).modal()
                    {
                        menu.handle(&event, outcome, &tasks)
                    } else {
                        outcome
                    };
                    let searching = nav.focus() == Some(Focus::Search);
                    let outcome = nav.resolve_search(&event, outcome);
                    let repaint = searching
                        || resizing
                        || dirty
                        || before != (pointer.visual(), panels.highlight())
                        || was_open
                        || menu.open();
                    let hit = match outcome {
                        pointer::Outcome::Activate(bars::Hit::Home(key)) => {
                            event = guide::Guide::shortcut(key);
                            None
                        }
                        pointer::Outcome::Activate(bars::Hit::Search(key)) => {
                            event =
                                Event::Key(event::KeyEvent::new(key, event::KeyModifiers::NONE));
                            None
                        }
                        pointer::Outcome::Activate(hit) => Some(hit),
                        _ => None,
                    };
                    if let Event::Resize(w, h) = event {
                        dimensions = (w, h);
                    } else if outcome == pointer::Outcome::Consume {
                        if !repaint {
                            continue;
                        }
                    } else if symbols.open() || matches!(hit, Some(bars::Hit::Symbols(_))) {
                        if let Some(args) = symbols.handle(&event, hit, &mut nav.warning) {
                            nav.tree.focus = false;
                            tasks.release_focus();
                            send(
                                Some(navigation::FILE),
                                "nvim_exec_lua",
                                vec!["VisualVimJump(...)".into(), Value::Array(args)],
                            )?;
                        }
                    } else if options.open() || matches!(hit, Some(bars::Hit::Options(_))) {
                        if options.handle(&event, hit, &mut prefs, &mut nav.warning) {
                            let args =
                                vec![prefs.to_string().into(), theme::editor_config().into()];
                            send(
                                Some(navigation::FILE),
                                "nvim_exec_lua",
                                vec!["VisualVimOptions(...)".into(), Value::Array(args)],
                            )?;
                        }
                    } else if let Some(changed) = picker.handle(
                        &event,
                        hit,
                        guide
                            .page()
                            .unwrap_or_else(|| active_focus(&selector, &nav, &tasks)),
                        &mut nav.warning,
                    ) {
                        if changed {
                            send(
                                None,
                                "nvim_exec_lua",
                                vec![
                                    "VisualVimTheme(...)".into(),
                                    Value::Array(vec![theme::editor_config().into()]),
                                ],
                            )?;
                        }
                    } else if let Some(bars::Hit::Layout(action)) = hit {
                        panels.apply(action, &mut nav.tree, &mut tasks, &mut nav.warning);
                    } else if let Some(bars::Hit::Group(action)) = hit {
                        nav.warning = None;
                        nav.tree.focus = false;
                        tasks.release_focus();
                        if matches!(action, "vertical" | "horizontal") {
                            guide.welcome = false;
                        }
                        send(
                            Some(navigation::FILE),
                            "nvim_exec_lua",
                            vec![
                                "return VisualVimFile('group', ...)".into(),
                                Value::Array(vec![action.into()]),
                            ],
                        )?;
                    } else if let Some(bars::Hit::Github(view)) = hit {
                        nav.warning = None;
                        github.open(view, &shell_root, &shell_tx);
                    } else if hit == Some(bars::Hit::Lazygit)
                        || (guide.page().is_none()
                            && !active_focus(&selector, &nav, &tasks).modal()
                            && matches!(event, Event::Key(k) if k.code == event::KeyCode::Char('g') && k.modifiers == event::KeyModifiers::ALT && k.kind != event::KeyEventKind::Release))
                    {
                        nav.warning = if let Some(issue) = menu.lazygit_issue {
                            guide.refresh_git();
                            Some(issue.into())
                        } else {
                            let size = (dimensions.0.max(1), dimensions.1.saturating_sub(1).max(1));
                            lazygit
                                .open(&shell_root, &shell_tx, size)
                                .err()
                                .map(|e| format!("Lazygit: {e}"))
                        };
                    } else if let Some(bars::Hit::File(action)) = hit {
                        if action.switches() && (tasks.runner.active() || nav.has_changes()) {
                            nav.warning = Some("Guarda los cambios y detén las tareas antes de cambiar de proyecto".into());
                        } else {
                            nav.warning = None;
                            saving_all = false;
                            files.start(action, &shell_root, nav.active_path(), &shell_tx);
                        }
                    } else if !guide.handle(&event, active_focus(&selector, &nav, &tasks)) {
                        if let Some(bars::Hit::Key(n)) = hit {
                            event = Event::Key(event::KeyEvent::new(
                                event::KeyCode::F(n),
                                event::KeyModifiers::NONE,
                            ));
                        }
                        let shell_allowed = !active_focus(&selector, &nav, &tasks).modal();
                        let toggle_shell = hit == Some(bars::Hit::Shell)
                            || matches!(&event,Event::Key(k)
                            if k.code == event::KeyCode::Char('j') && k.modifiers == event::KeyModifiers::ALT
                            && k.kind != event::KeyEventKind::Release);
                        let search_key = matches!(&event, Event::Key(k)
                            if matches!(k.code, event::KeyCode::F(3 | 7))
                                || (k.code == event::KeyCode::Char('p')
                                    && k.modifiers == event::KeyModifiers::CONTROL));
                        let effect = if shell_allowed && toggle_shell {
                            nav.tree.focus = false;
                            tasks.toggle_shell();
                            Effect::Draw
                        } else if hit == Some(bars::Hit::Output) {
                            nav.tree.focus = false;
                            tasks.focus_output();
                            Effect::Draw
                        } else if hit == Some(bars::Hit::Help) {
                            guide.help(active_focus(&selector, &nav, &tasks));
                            Effect::Draw
                        } else if let Some(bars::Hit::Task(index)) = hit {
                            nav.tree.focus = false;
                            tasks.invoke(index, &selector)
                        } else if let Some(bars::Hit::Document(button)) = hit {
                            nav.button(button, &mut tasks)
                        } else if let Some(bars::Hit::Result(revision, index)) = hit {
                            nav.open_result(revision, index)
                        } else if selector.is_open() {
                            Effect::Editor
                        } else if shell_allowed && !search_key && tasks.shell_input(&event) {
                            if tasks.shell.focused {
                                nav.tree.focus = false;
                            }
                            Effect::Draw
                        } else if !tasks.modal()
                            && let Some(effect) = nav.handle(&event, &mut tasks)
                        {
                            effect
                        } else {
                            tasks.handle(&event, &selector)
                        };
                        match effect {
                            Effect::Editor if !selector.handle(&event, dimensions.1) => {
                                let forward = if let Event::Mouse(ref mut m) = event {
                                    let col = codemap.grid_column(m.column, m.row);
                                    let inside = editor_size.contains((col, m.row).into());
                                    if inside {
                                        m.column = col - editor_size.x;
                                        m.row -= editor_size.y;
                                    }
                                    inside
                                } else {
                                    true
                                };
                                if forward && let Some((method, params)) = input::translate(event) {
                                    guide.welcome = false;
                                    send(None, method, params)?;
                                }
                                if !repaint && !was_captured {
                                    continue;
                                }
                            }
                            Effect::Lua(id, code, args) => {
                                if searching {
                                    nav.tree.focus = false;
                                    tasks.release_focus();
                                }
                                send(
                                    Some(id),
                                    "nvim_exec_lua",
                                    vec![code.into(), Value::Array(args)],
                                )?;
                            }
                            _ => {}
                        }
                    }
                }
                Message::Rpc(msg) if msg[1].as_str() == Some("vv_save_unnamed") => {
                    saving_all = true;
                    files.start(files::Action::SaveAs, &shell_root, None, &shell_tx);
                }
                Message::Rpc(msg)
                    if msg[0].as_u64() == Some(1)
                        && matches!(msg[1].as_u64(), Some(DOCUMENT | CLOSING)) =>
                {
                    if !msg[2].is_nil() {
                        if msg[1].as_u64() == Some(CLOSING) {
                            next_workspace = None;
                        }
                        saving_all = false;
                        let error = msg[2][1].as_str().unwrap_or("Error de archivo");
                        let line = error.lines().next().unwrap_or(error);
                        let detail = line
                            .rsplit_once(".lua:")
                            .and_then(|(_, msg)| msg.split_once(": "));
                        nav.warning = Some(detail.map_or(line, |(_, text)| text).into());
                    } else if msg[3].as_bool() == Some(true) && saving_all {
                        saving_all = false;
                        files.request =
                            Some(files::Request::Editor("save_all", Default::default()));
                    }
                }
                Message::Rpc(msg)
                    if msg[0].as_u64() == Some(1) && msg[1].as_u64() == Some(navigation::FILE) =>
                {
                    if !msg[2].is_nil() {
                        let err = msg[2][1].as_str().unwrap_or("Error al abrir el archivo");
                        nav.warning = Some(
                            err.lines()
                                .next()
                                .unwrap_or(err)
                                .rsplit(": ")
                                .next()
                                .unwrap_or(err)
                                .to_owned(),
                        );
                    }
                }
                Message::Rpc(msg) if msg[1].as_str() == Some("vv_map") => {
                    codemap.update(&msg[2][0]);
                }
                Message::Rpc(msg) if msg[1].as_str() == Some("vv_symbols") => {
                    symbols.update(&msg[2][0]);
                }
                Message::Rpc(msg) if msg[1].as_str() == Some("vv_status") => {
                    symbols.line = msg[2][0][0].as_u64().unwrap_or(1);
                    document = bars::Document::parse(&msg[2][0]);
                }
                Message::Rpc(msg) if msg[1].as_str() == Some("vv_completion") => {
                    nav.completing = msg[2][0].as_bool().unwrap_or(false);
                }
                Message::Rpc(msg) if msg[1].as_str() == Some("vv_backup_error") => {
                    nav.warning = Some("No se pudo generar la copia de recuperación".into());
                }
                Message::Rpc(msg) if msg[1].as_str() == Some("vv_backup") => {
                    let data = &msg[2][0];
                    if let Some(id) = data[0].as_u64() {
                        if let Err(err) = recovery.store.update(id, data[1].as_str()) {
                            send(
                                None,
                                "nvim_exec_lua",
                                vec![
                                    "VisualVimRetryBackup(...)".into(),
                                    Value::Array(vec![id.into()]),
                                ],
                            )?;
                            nav.warning = Some(format!("Error de copia de recuperación: {err}"));
                        } else {
                            continue;
                        }
                    }
                }
                Message::Rpc(msg)
                    if msg[0].as_u64() == Some(1) && msg[1].as_u64() == Some(recovery::RESTORE) =>
                {
                    recovery.restored(msg[3].as_u64());
                    if msg[3].is_u64() {
                        guide.welcome = false;
                    }
                }
                Message::Rpc(msg) if msg[1].as_str() == Some("vv_ready") => {
                    if session["tabs"].as_array().is_some_and(|t| !t.is_empty()) {
                        send(
                            None,
                            "nvim_exec_lua",
                            vec![
                                "VisualVimRestore(...)".into(),
                                Value::Array(vec![session.to_string().into()]),
                            ],
                        )?;
                    } else {
                        recovery.ready = true;
                    }
                }
                Message::Rpc(msg) if msg[1].as_str() == Some("vv_session") => {
                    if prefs["session"] == true
                        && let Some(path) = &session_path
                        && let Some(raw) = msg[2][0].as_str()
                        && let Ok(views) =
                            serde_json_lenient::from_str::<serde_json_lenient::Value>(raw)
                    {
                        config::save(
                            path,
                            &serde_json_lenient::json!({
                                "version": 1, "root": shell_root, "tabs": nav.session_tabs(&shell_root),
                                "views": views, "tree": prefs["panels"] != true || nav.tree.visible
                            }),
                        )?;
                    }
                    continue;
                }
                Message::Rpc(msg) if msg[1].as_str() == Some("vv_restored") => {
                    nav.restore_order(&session["tabs"]);
                    recovery.ready = true;
                }
                Message::Rpc(msg) if msg[1].as_str() == Some("vv_tabs") => {
                    nav.groups = msg[2][1].as_u64().unwrap_or_default();
                    nav.tabs(&msg[2][0]);
                    guide.welcome &= nav.untitled();
                }
                Message::Rpc(msg) if msg[1].as_str() == Some("vv_points") => {
                    tasks.update_points(&msg[2][0])
                }
                Message::Rpc(msg) if msg[1].as_str() == Some("vv_git") => guide.refresh_git(),
                Message::Rpc(msg) if msg[1].as_str() == Some("vv_refresh") => {
                    if nav.tree.changed() {
                        nav.tree.refresh();
                    } else if !dirty {
                        continue;
                    }
                }
                Message::Rpc(msg) if msg[0].as_u64() == Some(1) => tasks.reply(&msg),
                Message::Rpc(msg) => {
                    if msg[1].as_str() == Some("nvim_error_event") {
                        return Err(io::Error::other(msg[2].to_string()));
                    }
                    // poll() consumes the worker update, even when a partial Neovim
                    // redraw arrives at the same time as the last DAP event.
                    if (msg[1].as_str() != Some("redraw") || !grid.update(&msg[2])) && !dirty {
                        continue;
                    }
                }
                Message::End(reason) => {
                    return if child.wait()?.success() {
                        recovery.store.clean().map(|_| next_workspace)
                    } else {
                        Err(io::Error::other(format!(
                            "Neovim terminó con error: {reason}"
                        )))
                    };
                }
            }
        } else if !dirty {
            continue;
        }
        if let Some(request) = files.request.take() {
            use files::Request;
            let command = match request {
                Request::Create(path, template) => {
                    files.create(path, template, &shell_tx);
                    None
                }
                Request::Switch(ws) => {
                    next_workspace = Some(ws);
                    Some(("exit", Default::default()))
                }
                Request::Editor(cmd, path) => Some((cmd, path)),
            };
            if let Some((cmd, path)) = command {
                if cmd == "open" {
                    guide.welcome = false;
                    nav.tree.focus = false;
                    tasks.release_focus();
                }
                let args = vec![
                    Value::from(cmd),
                    Value::from(path.to_string_lossy().as_ref()),
                ];
                send(
                    Some(if cmd == "exit" { CLOSING } else { DOCUMENT }),
                    "nvim_exec_lua",
                    vec!["return VisualVimDocument(...)".into(), Value::Array(args)],
                )?;
            }
        }
        let verified = tasks.runner.output.lock().unwrap().debug.verified.take();
        if let Some(points) = verified {
            let entries = points
                .into_iter()
                .map(|(path, lines)| {
                    (
                        Value::from(path),
                        Value::Array(lines.into_iter().map(Value::from).collect()),
                    )
                })
                .collect();
            send(
                None,
                "nvim_exec_lua",
                vec![
                    "VisualVimVerified(...)".into(),
                    Value::Array(vec![Value::Map(entries)]),
                ],
            )?;
        }
        if let Some(args) = tasks.cursor() {
            send(
                Some(2),
                "nvim_exec_lua",
                vec![
                    "return VisualVimDebugCursor(...)".into(),
                    Value::Array(args),
                ],
            )?;
        }
        if lazygit.active() {
            let mut result = Ok(());
            terminal.draw(|frame| {
                result = lazygit.render(frame);
                bars::Status {
                    mode: &grid.mode,
                    document: document.as_ref(),
                    branch: guide.branch.as_deref(),
                    query: None,
                    header: false,
                    panel_visible: true,
                }
                .render(
                    frame,
                    &tasks,
                    &selector,
                    Focus::Lazygit,
                    tasks.runner.session(),
                );
                ui::theme().finish(frame.buffer_mut());
            })?;
            match result {
                Ok(()) => continue,
                Err(e) => {
                    nav.warning = Some(format!("Lazygit: {e}"));
                    lazygit.close();
                }
            }
        }
        if was_lazygit {
            guide.refresh_git();
            nav.tree.refresh();
            send(None, "nvim_command", vec!["silent! checktime".into()])?;
        }
        let previous_size = (editor_size.width, editor_size.height);
        terminal.draw(|frame| {
            // Resize events can trail the backend during a drag. Use one actual
            // frame size for the grid, borders, panels and mouse targets.
            let area = frame.area();
            dimensions = (area.width, area.height);
            let sizes = panels.view(dimensions, &nav.tree, &tasks);
            editor_size = nav.layout(dimensions, sizes);
            if nav.tree.area.is_empty() {
                nav.tree.focus = false;
            }
            if sizes.bottom == 0 {
                tasks.release_focus();
            }
            let focus = if files.active() {
                Focus::File
            } else if github.active() {
                Focus::Github
            } else if menu.open() {
                Focus::Menu
            } else if symbols.open() {
                Focus::Symbols
            } else if options.open() {
                Focus::Options
            } else if picker.is_open() {
                Focus::Theme
            } else {
                guide
                    .page()
                    .unwrap_or_else(|| active_focus(&selector, &nav, &tasks))
            };
            editor_size = symbols.bar(
                frame,
                editor_size,
                prefs["navigation"] == true
                    && !guide.welcome
                    && !nav.tree.area.intersects(nav.editor),
            );
            let rect = editor_size.intersection(area);
            frame.render_widget(&grid, rect);
            codemap.render(
                frame,
                &mut editor_size,
                prefs["codemap"] == true && !guide.welcome && !nav.tree.area.intersects(nav.editor),
                !focus.modal() && !recovery.open(),
            );
            let session = bars.render(
                frame,
                &tasks,
                &selector,
                focus,
                bars::Status {
                    mode: &grid.mode,
                    document: document.as_ref(),
                    branch: guide.branch.as_deref(),
                    query: nav.query_text(),
                    header: editor_size.y > 0,
                    panel_visible: sizes.bottom > 0,
                },
            );
            if let Some(msg) = &nav.warning {
                bars.warning(frame, msg, focus, &grid.mode);
            }
            // A floating tree covers part of the editor on narrow terminals.
            // Its rows must never share a mouse target with a welcome link.
            let mut home = rect;
            if rect.intersects(nav.tree.area) {
                home.width = home.width.min(nav.tree.area.x.saturating_sub(home.x));
            }
            guide.home(frame, home, focus);
            nav.render(frame, focus, guide.welcome);
            tasks.render(frame, focus, session, sizes);
            panels.buttons(frame, nav.tree.area, tasks.bottom_area);
            panels.render(frame, nav.tree.area, sizes, focus.modal());
            if guide.page().is_none() {
                nav.refresh_choices(&symbols, &tasks, &panels, &selector, &menu);
                nav.render_search(frame, &symbols);
                selector.render(
                    frame,
                    (!guide.welcome
                        && !recovery.open()
                        && !grid.busy
                        && focus == Focus::Editor
                        && grid.cursor.1 < rect.height
                        && grid.cursor.0 < rect.width)
                        .then_some((
                            grid.cursor.0.saturating_add(rect.x),
                            grid.cursor.1.saturating_add(rect.y),
                        )),
                );
            }
            guide.render(frame);
            picker.render(frame);
            options.render(frame);
            symbols.popup(frame, rect);
            bars.dropdown(frame, &menu, &tasks, &panels);
            pointer.render(
                frame.buffer_mut(),
                session,
                focus,
                bars.controls()
                    .chain(panels.controls())
                    .chain(nav.document_controls())
                    .chain(nav.search_controls())
                    .chain(guide.controls())
                    .chain(picker.controls())
                    .chain(options.controls())
                    .chain(symbols.controls()),
            );
            github.render(frame);
            files.render(frame);
            recovery.render(frame);
            ui::theme().finish(frame.buffer_mut());
        })?;
        if (editor_size.width, editor_size.height) != previous_size {
            send(
                None,
                "nvim_ui_try_resize",
                vec![
                    editor_size.width.max(1).into(),
                    editor_size.height.max(1).into(),
                ],
            )?;
        }
        tasks.shell.sync(&shell_root, &shell_tx);
    }
    Ok(None)
}

fn main() -> io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let path = args.next().unwrap_or_else(|| ".".into());
    if args.next().is_some() {
        return Err(io::Error::other(
            "Uso: visualvim [--doctor | carpeta, solución, proyecto o archivo]",
        ));
    }
    if path == "--doctor" {
        return tools::doctor();
    }
    let mut ws = Workspace::discover(std::path::Path::new(&path))?;
    if let Err(error) = config::migrate() {
        eprintln!("No se pudo completar la migración de preferencias · {error}");
    }
    theme::Picker::restore();
    let input = keyboard()?;
    let mut terminal = ratatui::init();
    let result = (|| -> io::Result<()> {
        execute!(
            io::stdout(),
            EnableMouseCapture,
            event::EnableFocusChange,
            EnableBracketedPaste
        )?;
        #[cfg(unix)]
        execute!(
            io::stdout(),
            event::PushKeyboardEnhancementFlags(
                event::KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
            )
        )?;
        loop {
            let prefs = config::preferences::load();
            let mut child = start(&ws, &prefs)?;
            let result = run(&input, ws, prefs, &mut child, &mut terminal);
            if child.try_wait()?.is_none() {
                let _ = child.kill();
                child.wait()?;
            }
            let Some(next) = result? else { return Ok(()) };
            ws = next;
        }
    })();
    #[cfg(unix)]
    let _ = execute!(io::stdout(), event::PopKeyboardEnhancementFlags);
    let _ = execute!(
        io::stdout(),
        DisableMouseCapture,
        event::DisableFocusChange,
        DisableBracketedPaste
    );
    ratatui::restore();
    platform::terminal_restored();
    result
}
