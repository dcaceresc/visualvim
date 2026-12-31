//! Messages carry results back to the currently active workspace.
use crate::i18n::tr;
pub mod input;
pub mod pointer;
use crate::{
    core::dotnet::{Catalog, Kind},
    core::github,
    core::platform,
    core::workspace::files,
    core::workspace::search,
};
use crossterm::event::{self, Event};
use rmpv::Value;
use std::{io, sync::mpsc, thread, time::Duration};

pub type Sender = mpsc::SyncSender<Message>;
pub type Keyboard = mpsc::Sender<Sender>;

pub enum Message {
    Tick,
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

// Sleep until work arrives, except while the task runner needs polling.
pub fn next(rx: &mpsc::Receiver<Message>, running: bool) -> io::Result<Message> {
    if running {
        match rx.recv_timeout(Duration::from_millis(40)) {
            Ok(msg) => return Ok(msg),
            Err(mpsc::RecvTimeoutError::Timeout) => return Ok(Message::Tick),
            Err(mpsc::RecvTimeoutError::Disconnected) => {}
        }
    } else if let Ok(msg) = rx.recv() {
        return Ok(msg);
    }
    Err(io::Error::other(tr("Canal de eventos cerrado")))
}

pub fn keyboard() -> io::Result<Keyboard> {
    let closing = platform::watch_close()?;
    let (input, channel) = mpsc::channel::<Sender>();
    let mut previous = crossterm::terminal::size()?;
    thread::spawn(move || {
        let Ok(mut keyboard) = channel.recv() else {
            return;
        };
        loop {
            let event = if closing() {
                Err(io::Error::new(
                    io::ErrorKind::Interrupted,
                    tr("Cierre de terminal"),
                ))
            } else {
                // Some PTYs change size without delivering a usable resize event.
                match event::poll(Duration::from_millis(200)) {
                    Ok(true) => event::read(),
                    Ok(false) => match crossterm::terminal::size() {
                        Ok(size) if size != previous => Ok(Event::Resize(size.0, size.1)),
                        _ => continue,
                    },
                    Err(e) => Err(e),
                }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runner_ticks_only_when_the_queue_is_empty() {
        let (tx, rx) = mpsc::sync_channel(1);
        tx.send(Message::Input(Ok(Event::Resize(80, 24)))).unwrap();
        assert!(matches!(
            next(&rx, true),
            Ok(Message::Input(Ok(Event::Resize(80, 24))))
        ));
        assert!(matches!(next(&rx, true), Ok(Message::Tick)));
    }

    #[test]
    fn closed_queue_stops_the_loop_even_when_running() {
        let (tx, rx) = mpsc::sync_channel(1);
        drop(tx);
        assert!(next(&rx, false).is_err());
        assert!(next(&rx, true).is_err());
    }
}
