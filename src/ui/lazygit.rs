use crate::i18n::tr;
// Lazygit owns its own Neovim terminal. The bottom panel stays alive, even
// when a resize would normally hide it or move focus back to the editor.
use crate::{
    core::terminal::{Host, Program},
    event::{Message, input},
    ui::editor::grid::Grid,
};
use crossterm::event::Event;
use ratatui::{Frame, layout::Rect};
use rmpv::Value;
use std::path::Path;
use std::{io, sync::mpsc::SyncSender};

#[derive(Default)]
pub struct Lazygit {
    host: Option<Host>,
    grid: Grid,
    generation: u64,
}

impl Lazygit {
    pub fn active(&self) -> bool {
        self.host.is_some()
    }

    pub fn open(
        &mut self,
        root: &Path,
        tx: &SyncSender<Message>,
        size: (u16, u16),
    ) -> io::Result<()> {
        self.generation += 1;
        self.grid = Grid::default();
        self.host = Some(Host::start(
            root,
            tx.clone(),
            self.generation,
            size,
            Program::Lazygit,
            super::terminal_colors(),
        )?);
        Ok(())
    }

    pub fn close(&mut self) {
        self.host = None;
        self.grid = Grid::default();
    }

    // A late EOF from a previous host must not dismiss a reopened session.
    pub fn update(&mut self, id: u64, msg: Value) -> io::Result<bool> {
        let Some(host) = self.host.as_mut().filter(|_| id == self.generation) else {
            return Ok(false);
        };
        match msg[1].as_str() {
            Some("redraw") => return Ok(self.grid.update(&msg[2])),
            Some("vv_ready") => host.title = msg[2][0].as_str().unwrap_or("Lazygit").into(),
            Some("vv_exit") if msg[2][0].as_i64() == Some(0) => self.close(),
            Some("vv_exit") => {
                return Err(io::Error::other(tr_format!(
                    "salió con código {}",
                    "exited with code {}",
                    msg[2][0]
                )));
            }
            Some("vv_failed") => return Err(io::Error::other(tr("no se pudo iniciar el proceso"))),
            Some("nvim_error_event") => {
                return Err(io::Error::other(
                    msg[2][1]
                        .as_str()
                        .unwrap_or(tr("error de terminal"))
                        .to_owned(),
                ));
            }
            _ if msg.is_nil() => return Err(io::Error::other(tr("terminal desconectada"))),
            _ => return Ok(false),
        }
        Ok(true)
    }

    pub fn input(&mut self, event: Event) -> io::Result<()> {
        if let Event::Mouse(mouse) = &event
            && self.host.as_ref().is_some_and(|h| mouse.row >= h.size.1)
        {
            return Ok(());
        }
        if let Some(host) = &mut self.host
            && !host.title.is_empty()
            && let Some((method, args)) = input::translate(event)
        {
            host.send(method, args)?;
        }
        Ok(())
    }

    pub fn render(&mut self, f: &mut Frame) -> io::Result<()> {
        let Some(host) = &mut self.host else {
            return Ok(());
        };
        let area = f.area();
        host.resize((area.width.max(1), area.height.saturating_sub(1).max(1)))?;
        let body = Rect::new(0, 0, area.width, area.height.saturating_sub(1));
        f.render_widget(&self.grid, body);
        if self.grid.cursor.0 < body.width && self.grid.cursor.1 < body.height {
            f.set_cursor_position(self.grid.cursor);
        }
        Ok(())
    }
}
