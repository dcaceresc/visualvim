use crate::ui::theme;
use crossterm::event::{Event, MouseButton::Left, MouseEventKind as Mouse};
use ratatui::{Frame, layout::Rect, style::Modifier};
use rmpv::Value;

#[derive(Default)]
pub struct CodeMap {
    win: u64,
    buf: u64,
    x: u16,
    y: u16,
    visible: (u16, u16),
    rows: Vec<u8>,
    interactive: bool,
    area: Rect,
    dragging: bool,
}

impl CodeMap {
    pub fn update(&mut self, view: &Value) {
        let n = |i: usize| view[i].as_u64().unwrap_or_default();
        if (self.win, self.buf) != (n(0), n(1)) {
            self.dragging = false;
        }
        self.win = n(0);
        self.buf = n(1);
        self.x = n(2) as u16;
        self.y = n(3) as u16;
        self.visible = (n(4) as u16, n(5) as u16);
        self.rows = view[6]
            .as_array()
            .into_iter()
            .flatten()
            .map(|v| v.as_u64().unwrap_or_default() as u8)
            .collect();
    }

    pub fn render(
        &mut self,
        frame: &mut Frame,
        editor: &mut Rect,
        enabled: bool,
        interactive: bool,
    ) {
        self.interactive = interactive;
        self.area = Rect::default();
        if !enabled || editor.width < 64 || editor.height < 6 {
            self.dragging = false;
            return;
        }
        // Reserve a real cell outside Neovim. For an interior split insert it
        // before the separator, keeping the separator itself draggable.
        editor.width -= 1;
        let rows = &self.rows;
        let x = editor.x + self.x;
        let y = editor.y + self.y;
        if x > editor.right() || y + rows.len() as u16 > editor.bottom() {
            return;
        }
        self.area = Rect::new(x, y, 1, rows.len() as u16);
        let visible = self.visible.0..=self.visible.1;
        let t = theme();
        let buf = frame.buffer_mut();
        for (offset, value) in rows.iter().enumerate() {
            let row = y + offset as u16;
            if x < editor.right() {
                let start = buf.index_of(x, row);
                buf.content[start..=start + usize::from(editor.right() - x)].rotate_right(1);
            }
            let inside = visible.contains(&(offset as u16));
            let (symbol, mut style) = match *value {
                0 if inside && crate::ui::theme::tui() => (
                    "█",
                    t.secondary.fg(ratatui::style::Color::from_u32(0x52677e)),
                ),
                0 if inside => ("█", t.accent),
                0 => ("│", t.secondary),
                1 => ("E", t.error),
                2 => ("W", t.warning),
                3 => ("!", t.error),
                4 => ("●", t.accent),
                5 | 7 => ("◆", t.error),
                _ => ("◇", t.warning),
            };
            if inside && *value != 0 {
                style = style.add_modifier(Modifier::REVERSED);
            }
            let cell = &mut buf[(x, row)];
            cell.reset();
            cell.set_symbol(symbol).set_style(t.editor.patch(style));
        }
    }

    pub fn grid_column(&self, x: u16, y: u16) -> u16 {
        x - u16::from((self.area.y..self.area.bottom()).contains(&y) && x > self.area.x)
    }

    pub fn handle(&mut self, event: &Event) -> Option<String> {
        if !self.interactive {
            self.dragging = false;
            return None;
        }
        let Event::Mouse(m) = event else {
            self.dragging = false;
            return None;
        };
        match m.kind {
            Mouse::Down(Left) => self.dragging = self.area.contains((m.column, m.row).into()),
            Mouse::Drag(Left) => (),
            Mouse::Up(Left) if std::mem::take(&mut self.dragging) => return Some(String::new()),
            _ => return None,
        }
        if !self.dragging || self.area.height < 2 {
            return None;
        }
        let last = self.area.height - 1;
        let offset = m.row.saturating_sub(self.area.y).min(last);
        // Queue jumps with keyboard input. A synchronous Lua RPC can be
        // overtaken by Neovim's fast nvim_input when the user starts typing.
        Some(format!(
            "<Cmd>lua VisualVimMapJump({},{},{offset},{last})<CR>",
            self.win, self.buf
        ))
    }
}
