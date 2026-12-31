use crate::i18n::tr;
use crate::{
    core::terminal::{Host, Program},
    event::{Message, input},
    ui::{self, editor::grid::Grid},
};
use crossterm::event::{Event, KeyCode, KeyEventKind, MouseEventKind};
use ratatui::{layout::Rect, style::Style};
use rmpv::Value;
use std::{path::Path, sync::mpsc::SyncSender};

#[derive(Default)]
pub struct Shell {
    host: Option<Host>,
    panel_style: Style,
    grid: Grid,
    id: u64,
    status: String,
    pub focused: bool,
    pub area: Rect,
}

impl Shell {
    fn stopped(&mut self, message: String) {
        self.host = None;
        self.focused = false;
        self.status = message;
        self.grid = Grid::default();
    }

    pub fn update(&mut self, id: u64, msg: Value) -> bool {
        if self.host.is_none() || id != self.id {
            return false;
        }
        match msg[1].as_str() {
            Some("redraw") => return self.grid.update(&msg[2]),
            Some("vv_ready") => {
                self.host.as_mut().unwrap().title = msg[2][0].as_str().unwrap_or_default().into();
            }
            Some("vv_failed") => {
                self.stopped(tr("No se pudo iniciar el intérprete · Alt+J reintentar").into())
            }
            Some("vv_exit") => self.stopped(tr_format!(
                "Sesión cerrada ({}) · Alt+J reiniciar",
                "Session ended ({}) · Alt+J to restart",
                msg[2][0]
            )),
            Some("nvim_error_event") => {
                self.stopped(msg[2][1].as_str().unwrap_or(tr("Error de terminal")).into())
            }
            _ if msg.is_nil() => self.stopped(tr("Terminal desconectada · Alt+J reiniciar").into()),
            _ => return false,
        }
        true
    }

    // Hidden panels retain their PTY and its last useful dimensions.
    pub fn sync(&mut self, root: &Path, tx: &SyncSender<Message>) {
        if self.area.width < 12 || self.area.height < 3 {
            self.focused = false;
            return;
        }
        let size = (self.area.width, self.area.height - 1);
        let result = if let Some(host) = &mut self.host {
            host.resize(size).and_then(|_| {
                if self.panel_style != ui::theme().panel {
                    self.panel_style = ui::theme().panel;
                    host.colors(ui::terminal_colors())?;
                }
                Ok(())
            })
        } else if self.focused {
            self.id += 1;
            self.panel_style = ui::theme().panel;
            Host::start(
                root,
                tx.clone(),
                self.id,
                size,
                Program::Shell,
                ui::terminal_colors(),
            )
            .map(|host| self.host = Some(host))
        } else {
            Ok(())
        };
        if let Err(e) = result {
            self.stopped(format!("Terminal: {e}"));
        }
    }

    pub fn input(&mut self, event: &Event) -> bool {
        if !self.focused && !matches!(event, Event::Mouse(_)) {
            return false;
        }
        let mut event = event.clone();
        match &mut event {
            Event::Mouse(m) => {
                if !self.area.contains((m.column, m.row).into()) {
                    if matches!(m.kind, MouseEventKind::Down(_)) {
                        self.focused = false;
                    }
                    return false;
                }
                if matches!(
                    m.kind,
                    MouseEventKind::Down(crossterm::event::MouseButton::Left)
                ) {
                    self.focused = true;
                }
                if !matches!(
                    m.kind,
                    MouseEventKind::ScrollUp | MouseEventKind::ScrollDown
                ) || m.row == self.area.y
                {
                    return true;
                }
                m.row -= self.area.y + 1;
                m.column -= self.area.x;
            }
            Event::Key(k) if k.code == KeyCode::Esc && k.kind != KeyEventKind::Release => {
                self.focused = false;
                return true;
            }
            Event::Key(k) if k.kind == KeyEventKind::Release => return true,
            Event::Key(k) if matches!(k.code, KeyCode::F(_)) => {
                self.focused = false;
                return false;
            }
            Event::Key(_) | Event::Paste(_) => {}
            _ => return false,
        }
        if let Some(host) = &mut self.host
            && let Some((method, args)) = input::translate(event)
            && let Err(e) = host.send(method, args)
        {
            self.stopped(format!("Terminal: {e}"));
        }
        true
    }

    pub fn title(&self) -> Option<&str> {
        self.host.as_ref().map(|host| host.title.as_str())
    }

    pub fn screen(&self) -> Result<&Grid, &str> {
        self.host.as_ref().map(|_| &self.grid).ok_or(&self.status)
    }
}
