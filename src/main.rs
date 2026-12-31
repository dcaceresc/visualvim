mod app;
mod bars;
mod codemap;
mod config;
mod core;
mod dap;
mod event;
mod files;
mod github;
mod grid;
mod guide;
mod layout;
mod navigation;
mod platform;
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
use crossterm::{
    event::{
        self as terminal_event, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste,
        EnableMouseCapture,
    },
    execute,
};
use std::io;
use workspace::Workspace;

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
    let ws = Workspace::discover(std::path::Path::new(&path))?;
    if let Err(error) = config::migrate() {
        eprintln!("No se pudo completar la migración de preferencias · {error}");
    }
    theme::Picker::restore();
    let input = event::keyboard()?;
    let mut terminal = ratatui::init();
    let result = (|| -> io::Result<()> {
        execute!(
            io::stdout(),
            EnableMouseCapture,
            terminal_event::EnableFocusChange,
            EnableBracketedPaste
        )?;
        #[cfg(unix)]
        execute!(
            io::stdout(),
            terminal_event::PushKeyboardEnhancementFlags(
                terminal_event::KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
            )
        )?;
        app::run(ws, &input, &mut terminal)
    })();
    #[cfg(unix)]
    let _ = execute!(io::stdout(), terminal_event::PopKeyboardEnhancementFlags);
    let _ = execute!(
        io::stdout(),
        DisableMouseCapture,
        terminal_event::DisableFocusChange,
        DisableBracketedPaste
    );
    ratatui::restore();
    platform::terminal_restored();
    result
}
