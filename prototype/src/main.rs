mod dap;
mod grid;
mod input;
mod navigation;
mod runner;
mod search;
mod selector;
mod tasks;
mod tree;
use tasks::{Effect, Tasks};
mod workspace;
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
    Input(io::Result<Event>),
    End(String),
    Loaded(Catalog),
    Results(search::Results),
    Evaluated(usize, Option<Kind>),
}

fn start(ws: &Workspace) -> io::Result<Child> {
    let mut cmd = Command::new("nvim");
    cmd.args([
        "--embed",
        "-i",
        "NONE",
        "-u",
        concat!(env!("CARGO_MANIFEST_DIR"), "/init.lua"),
    ])
    .env("NVIM_APPNAME", "visualvim-poc")
    .env("VISUALVIM_UI", "1")
    .stdin(Stdio::piped())
    .stdout(Stdio::piped());
    cmd.current_dir(&ws.root);
    if let Some(path) = &ws.file {
        cmd.arg("--").arg(path);
    }
    cmd.spawn()
}

fn run(
    ws: Workspace,
    child: &mut Child,
    terminal: &mut ratatui::DefaultTerminal,
) -> io::Result<()> {
    let mut writer = child.stdin.take().unwrap();
    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let (tx, rx) = mpsc::sync_channel(128);
    let mut nav = navigation::Navigation::new(ws.root.clone(), tx.clone());
    let mut selector = selector::Selector::new(ws, tx.clone());
    // Closing a terminal can send SIGHUP before the input reader sees EOF.
    // Return through the event loop so Runner::drop can stop the active group.
    let closing = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    for signal in [signal_hook::consts::SIGHUP, signal_hook::consts::SIGTERM] {
        signal_hook::flag::register(signal, closing.clone())?;
    }
    let keyboard = tx.clone();
    let mut previous = crossterm::terminal::size()?;
    thread::spawn(move || {
        loop {
            if closing.load(std::sync::atomic::Ordering::Relaxed) {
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
            if keyboard.send(Message::Input(event)).is_err() || failed {
                break;
            }
        }
    });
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
    let mut editor_size = nav.layout(dimensions, 0);
    let mut tasks = Tasks::default();
    let options = Value::Map(vec![
        ("rgb".into(), true.into()),
        ("ext_linegrid".into(), true.into()),
    ]);
    send(
        None,
        "nvim_ui_attach",
        vec![
            editor_size.width.max(1).into(),
            editor_size.height.max(1).into(),
            options,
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
        if let Some(message) = message {
            match message {
                Message::Loaded(catalog) => {
                    selector.loaded(catalog);
                    let (name, projects) = selector.tree_data();
                    nav.tree.catalog(name, projects);
                }
                Message::Results(results) => {
                    if let Some(Effect::Lua(id, code, args)) = nav.results(results) {
                        send(
                            Some(id),
                            "nvim_exec_lua",
                            vec![code.into(), Value::Array(args)],
                        )?;
                    }
                }
                Message::Evaluated(i, kind) => selector.evaluated(i, kind),
                Message::Input(event) => {
                    let mut event = event?;
                    if let Event::Resize(w, h) = event {
                        dimensions = (w, h);
                    } else {
                        let effect = if selector.is_open() {
                            Effect::Editor
                        } else if !tasks.modal()
                            && let Some(effect) = nav.handle(&event, &mut tasks, &selector)
                        {
                            effect
                        } else {
                            tasks.handle(&event, &selector, dimensions)
                        };
                        match effect {
                            Effect::Editor if !selector.handle(&event, dimensions.1) => {
                                if let Event::Mouse(ref mut m) = event {
                                    if !nav.editor.contains((m.column, m.row).into()) {
                                        continue;
                                    }
                                    m.row -= nav.editor.y;
                                }
                                if let Some((method, params)) = input::translate(event) {
                                    send(None, method, params)?;
                                }
                                if !dirty {
                                    continue;
                                }
                            }
                            Effect::Lua(id, code, args) => send(
                                Some(id),
                                "nvim_exec_lua",
                                vec![code.into(), Value::Array(args)],
                            )?,
                            _ => {}
                        }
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
                Message::Rpc(msg) if msg[1].as_str() == Some("vv_tabs") => nav.tabs(&msg[2][0]),
                Message::Rpc(msg) if msg[1].as_str() == Some("vv_points") => {
                    tasks.update_points(&msg[2][0])
                }
                Message::Rpc(msg) if msg[1].as_str() == Some("vv_refresh") => {
                    if !nav.tree.changed() {
                        continue;
                    }
                    nav.tree.refresh();
                }
                Message::Rpc(msg) if msg[0].as_u64() == Some(1) => tasks.reply(&msg),
                Message::Rpc(msg) => {
                    if msg[1].as_str() == Some("nvim_error_event") {
                        return Err(io::Error::other(msg[2].to_string()));
                    }
                    if msg[1].as_str() != Some("redraw") || !grid.update(&msg[2]) {
                        continue;
                    }
                }
                Message::End(reason) => {
                    return if child.wait()?.success() {
                        Ok(())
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
        let wanted = nav.layout(dimensions, tasks.height(dimensions.1));
        if wanted != editor_size {
            send(
                None,
                "nvim_ui_try_resize",
                vec![wanted.width.max(1).into(), wanted.height.max(1).into()],
            )?;
            editor_size = wanted;
        }
        terminal.draw(|frame| {
            let area = frame.area();
            let rect = editor_size.intersection(area);
            frame.render_widget(&grid, rect);
            nav.render(frame);
            tasks.render(frame, &grid.mode);
            nav.render_search(frame);
            selector.render(
                frame,
                &grid.mode,
                (!grid.busy
                    && !tasks.captures()
                    && !nav.captures()
                    && grid.cursor.1 < rect.height
                    && grid.cursor.0 < rect.width)
                    .then_some((grid.cursor.0, grid.cursor.1.saturating_add(rect.y))),
            );
        })?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let path = args.next().unwrap_or_else(|| ".".into());
    if args.next().is_some() {
        return Err(io::Error::other(
            "Uso: visualvim [carpeta, solución, proyecto o archivo]",
        ));
    }
    let ws = Workspace::discover(std::path::Path::new(&path))?;
    let mut child = start(&ws)?;
    let mut terminal = ratatui::init();
    let result = execute!(io::stdout(), EnableMouseCapture, EnableBracketedPaste)
        .and_then(|_| run(ws, &mut child, &mut terminal));
    let _ = execute!(io::stdout(), DisableMouseCapture, DisableBracketedPaste);
    ratatui::restore();
    if child.try_wait()?.is_none() {
        let _ = child.kill();
        child.wait()?;
    }
    result
}
