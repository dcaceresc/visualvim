use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::Widget,
};
use rmpv::Value;
use std::collections::HashMap;

#[derive(Default, Clone)]
struct Cell {
    text: String,
    highlight: u64,
}

#[derive(Default)]
pub struct Grid {
    cells: Vec<Cell>,
    width: usize,
    base: Style,
    styles: HashMap<u64, Style>,
    pub cursor: (u16, u16),
    pub mode: String,
    pub busy: bool,
}

fn number(v: &Value) -> usize {
    v.as_u64().unwrap_or_default() as usize
}
fn array(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn style(value: &Value) -> Style {
    let mut style = Style::default();
    for (key, v) in value.as_map().into_iter().flatten() {
        style = match key.as_str().unwrap_or_default() {
            "foreground" => style.fg(Color::from_u32(number(v) as u32)),
            "background" => style.bg(Color::from_u32(number(v) as u32)),
            "bold" => style.bold(),
            "italic" => style.italic(),
            "underline" | "undercurl" => style.underlined(),
            "reverse" => style.add_modifier(Modifier::REVERSED),
            "strikethrough" => style.add_modifier(Modifier::CROSSED_OUT),
            _ => style,
        };
    }
    style
}

impl Grid {
    // ext_linegrid uses a single composed grid, including floating windows.
    pub fn update(&mut self, events: &Value) -> bool {
        let mut flush = false;
        for event in array(events) {
            let Some((name, calls)) = array(event).split_first() else {
                continue;
            };
            for call in calls {
                let args = array(call);
                match name.as_str().unwrap_or_default() {
                    "grid_resize" => {
                        self.width = number(&args[1]);
                        self.cells = vec![Cell::default(); self.width * number(&args[2])];
                    }
                    "default_colors_set" => {
                        self.base = Style::default();
                        if let Some(rgb) = args[0].as_u64() {
                            self.base = self.base.fg(Color::from_u32(rgb as u32));
                        }
                        if let Some(rgb) = args[1].as_u64() {
                            self.base = self.base.bg(Color::from_u32(rgb as u32));
                        }
                    }
                    "grid_clear" => self.cells.fill(Cell::default()),
                    "grid_line" => self.line(args),
                    "grid_scroll" => self.scroll(args),
                    "grid_cursor_goto" => {
                        self.cursor = (number(&args[2]) as u16, number(&args[1]) as u16)
                    }
                    "hl_attr_define" => {
                        self.styles.insert(number(&args[0]) as u64, style(&args[1]));
                    }
                    "mode_change" => self.mode = args[0].as_str().unwrap_or_default().to_owned(),
                    "busy_start" => self.busy = true,
                    "busy_stop" => self.busy = false,
                    "flush" => flush = true,
                    _ => {}
                }
            }
        }
        flush
    }

    fn line(&mut self, args: &[Value]) {
        let mut index = number(&args[1]) * self.width + number(&args[2]);
        let mut highlight = 0;
        for part in array(&args[3]) {
            let fields = array(part);
            if let Some(id) = fields.get(1) {
                highlight = number(id) as u64;
            }
            for _ in 0..fields.get(2).map(number).unwrap_or(1) {
                let Some(cell) = self.cells.get_mut(index) else {
                    return;
                };
                cell.text.clear();
                cell.text.push_str(fields[0].as_str().unwrap_or_default());
                cell.highlight = highlight;
                index += 1;
            }
        }
    }

    // Neovim redraws exposed rows. Swap cells so scrolling reuses their storage.
    fn scroll(&mut self, args: &[Value]) {
        let (top, bottom, left, right) = (
            number(&args[1]),
            number(&args[2]),
            number(&args[3]),
            number(&args[4]),
        );
        let rows = args[5].as_i64().unwrap_or_default();
        let delta = rows.unsigned_abs() as usize;
        for offset in delta..bottom - top {
            let row = if rows > 0 {
                top + offset
            } else {
                bottom - 1 - offset + delta
            };
            for col in left..right {
                self.cells
                    .swap(row * self.width + col, (row - delta) * self.width + col);
            }
        }
    }
}

impl Widget for &Grid {
    fn render(self, area: Rect, buf: &mut Buffer) {
        buf.set_style(area, self.base);
        if self.width == 0 {
            return;
        }
        for (y, row) in self
            .cells
            .chunks(self.width)
            .take(area.height.into())
            .enumerate()
        {
            for (x, cell) in row.iter().take(area.width.into()).enumerate() {
                if cell.text.is_empty() {
                    continue;
                }
                let dst = &mut buf[(area.x + x as u16, area.y + y as u16)];
                dst.set_symbol(&cell.text);
                if let Some(style) = self.styles.get(&cell.highlight) {
                    dst.set_style(*style);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_preserves_style_and_repetitions() {
        let mut grid = Grid {
            width: 4,
            cells: vec![Cell::default(); 4],
            ..Grid::default()
        };
        grid.line(&[
            1.into(),
            0.into(),
            0.into(),
            Value::Array(vec![
                Value::Array(vec!["a".into(), 3.into(), 3.into()]),
                Value::Array(vec!["ñ".into()]),
            ]),
        ]);
        assert_eq!(grid.cells[2].text, "a");
        assert_eq!(grid.cells[3].text, "ñ");
        assert_eq!(grid.cells[3].highlight, 3);
    }

    #[test]
    fn partial_scroll_moves_only_selected_columns_in_both_directions() {
        let mut grid = Grid {
            width: 2,
            cells: (0..8)
                .map(|n| Cell {
                    text: n.to_string(),
                    highlight: 0,
                })
                .collect(),
            ..Grid::default()
        };
        let scroll = |rows: i32| {
            [
                1.into(),
                0.into(),
                4.into(),
                1.into(),
                2.into(),
                rows.into(),
                0.into(),
            ]
        };
        grid.scroll(&scroll(1));
        assert_eq!(grid.cells[1].text, "3");
        assert_eq!(grid.cells[5].text, "7");
        assert_eq!(grid.cells[2].text, "2");
        grid.scroll(&scroll(-1));
        assert_eq!(grid.cells[3].text, "3");
        assert_eq!(grid.cells[7].text, "7");
    }
}
