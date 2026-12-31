use crate::i18n::tr;
#[macro_use]
mod i18n;
mod app;
mod config;
mod core;
mod event;
mod ui;
use crate::core::{
    platform::{self, tools},
    workspace::Workspace,
};
use crossterm::{
    event::{
        self as terminal_event, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste,
        EnableMouseCapture,
    },
    execute,
};
use std::io;

fn main() -> io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let path = args.next().unwrap_or_else(|| ".".into());
    if args.next().is_some() {
        i18n::set_language(&config::preferences::load()["language"]);
        return Err(io::Error::other(tr(
            "Uso: visualvim [--doctor | --version | carpeta, solución, proyecto o archivo]",
        )));
    }
    if path == "--version" {
        println!("visualvim {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if path == "--doctor" {
        i18n::set_language(&config::preferences::load()["language"]);
        return tools::doctor();
    }
    let ws = Workspace::discover(std::path::Path::new(&path))?;
    if let Err(error) = config::migrate() {
        i18n::set_language(&config::preferences::load()["language"]);
        eprintln!(
            "{}",
            tr_format!(
                "No se pudo completar la migración de preferencias · {error}",
                "Could not migrate preferences · {error}"
            )
        );
    }
    ui::theme::Picker::restore();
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
