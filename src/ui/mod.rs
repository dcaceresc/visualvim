//! Shared colors and focus cues for the terminal and embedded editor.
use crate::i18n::tr;
pub mod bars;
pub mod bottom;
pub mod dialogs;
pub mod editor;
pub mod explorer;
pub mod layout;
pub mod lazygit;
pub mod theme;

use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Block, Paragraph},
};

pub use crate::ui::theme::active as theme;

fn terminal_colors() -> crate::core::terminal::Colors {
    let panel = theme().panel;
    [panel.fg, panel.bg].map(|c| c.map(|v| v.to_string()))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Focus {
    File,
    Menu,
    Theme,
    Options,
    Symbols,
    Editor,
    Help,
    Github,
    Lazygit,
    Tree,
    Search,
    Documents,
    Projects,
    Tasks,
    Output,
    Terminal,
    Problems,
    Variables,
    Stack,
}

impl Focus {
    pub fn modal(self) -> bool {
        matches!(
            self,
            Self::File
                | Self::Menu
                | Self::Theme
                | Self::Options
                | Self::Symbols
                | Self::Projects
                | Self::Tasks
                | Self::Search
                | Self::Documents
                | Self::Help
                | Self::Github
                | Self::Lazygit
        )
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::File => tr("Archivo"),
            Self::Menu => tr("Menú"),
            Self::Theme => tr("Tema"),
            Self::Options => tr("Opciones"),
            Self::Symbols => tr("Símbolos"),
            Self::Help => tr("Ayuda"),
            Self::Github => "GitHub",
            Self::Lazygit => "Lazygit",
            Self::Editor => "Editor",
            Self::Tree => tr("Árbol"),
            Self::Documents => tr("Documentos"),
            Self::Search => tr("Búsqueda"),
            Self::Projects => tr("Proyecto"),
            Self::Tasks => tr("Tareas"),
            Self::Output => tr("Salida"),
            Self::Terminal => "Terminal",
            Self::Problems => tr("Problemas"),
            Self::Variables => "Variables",
            Self::Stack => tr("Pila"),
        }
    }
}

pub fn framed(width: u16, height: u16) -> bool {
    width >= crate::ui::explorer::DOCK_WIDTH && height >= 24
}

// Leave one column between adjoining frames when the dock has room.
pub fn left_pane(mut rect: Rect, width: u16) -> Rect {
    if width >= 120 {
        rect.width = rect.width.saturating_sub(1);
    }
    inset(rect)
}

pub fn inset(rect: Rect) -> Rect {
    rect.inner(ratatui::layout::Margin::new(1, 1))
}

fn focus_border() -> Style {
    if crate::ui::theme::tui() {
        theme().accent.fg(ratatui::style::Color::from_u32(0xa48ae8))
    } else {
        theme().accent
    }
}

// Draw outside the content rectangle so the border never takes a mouse target.
pub fn outline(f: &mut Frame, inner: Rect, focused: bool) {
    use ratatui::{
        style::{Color, Modifier},
        widgets::BorderType,
    };
    if inner.is_empty() {
        return;
    }
    let outer = Rect::new(inner.x - 1, inner.y - 1, inner.width + 2, inner.height + 2);
    let mut style = theme().panel.patch(theme().secondary);
    if focused {
        style = style.patch(focus_border()).add_modifier(Modifier::BOLD);
    } else if crate::ui::theme::tui() {
        style = style.fg(Color::from_u32(0x647188));
    }
    f.render_widget(
        Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(style),
        outer,
    );
}

pub fn gradient(f: &mut Frame, area: Rect, reverse: bool) {
    use ratatui::style::Color;
    if !crate::ui::theme::tui() || area.is_empty() {
        return;
    }
    let end = u32::from(area.width.saturating_sub(1)).max(1);
    for x in 0..area.width {
        let t = if reverse {
            end - u32::from(x)
        } else {
            u32::from(x)
        };
        let mix = |a: u32, b: u32| ((a * (end - t) + b * t) / end) as u8;
        let cell = &mut f.buffer_mut()[(area.x + x, area.y)];
        cell.set_fg(Color::White)
            .set_bg(Color::Rgb(mix(19, 115), mix(112, 65), mix(134, 179)));
    }
}

pub fn popup(title: &str) -> Block<'_> {
    Block::bordered()
        .border_type(ratatui::widgets::BorderType::Rounded)
        .title(Span::styled(title, theme().section))
        .style(theme().panel)
        .border_style(focus_border())
}

// Paragraph fills the entire hit area, including padding at the end of a row.
pub fn row(frame: &mut Frame, rect: Rect, text: &str, style: Style, selected: bool) {
    list_row(frame, rect, text, style, selected, true);
}

pub fn list_row(
    frame: &mut Frame,
    rect: Rect,
    text: &str,
    style: Style,
    selected: bool,
    focused: bool,
) {
    let (marker, style) = match (selected, focused) {
        (true, true) => ("> ", theme().selected),
        (true, false) => ("· ", theme().retained),
        (false, _) => ("  ", style),
    };
    let line = Line::from(vec![Span::raw(marker), Span::raw(text)]);
    frame.render_widget(Paragraph::new(line).style(style), rect);
}

// Each marker occupies one terminal cell, even when focus moves.
pub fn tab(active: bool, focused: bool) -> (&'static str, Style) {
    match (active, focused) {
        (true, true) => (">", theme().focused_tab),
        (true, false) => ("•", theme().section),
        (false, _) => (" ", theme().inactive_tab),
    }
}

pub fn header(frame: &mut Frame, rect: Rect, icon: char, text: &str, focused: bool) {
    let mark = if focused { '>' } else { icon };
    let style = if focused {
        theme().header
    } else {
        theme().bar.add_modifier(ratatui::style::Modifier::BOLD)
    };
    frame.render_widget(Paragraph::new(format!("{mark} {text}")).style(style), rect);
}

// Keep the edit point visible without modifying the query sent to the search worker.
pub fn input_line(prefix: &str, term: &str, width: u16) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    use unicode_width::UnicodeWidthStr;
    let width = usize::from(width);
    if width == 0 {
        return String::new();
    }
    let prefix = if prefix.width() < width { prefix } else { "" };
    let room = width - prefix.width() - 1;
    let text = term.replace('\t', " ");
    if text.width() <= room {
        return format!("{prefix}{text}▏");
    }
    if room == 0 {
        return format!("{prefix}▏");
    }
    let mut left = room - 1;
    let mut start = text.len();
    for (index, grapheme) in text.grapheme_indices(true).rev() {
        let Some(rest) = left.checked_sub(grapheme.width()) else {
            break;
        };
        left = rest;
        start = index;
    }
    format!("{prefix}…{}▏", &text[start..])
}

pub(crate) fn middle(s: &str, width: usize) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    use unicode_width::UnicodeWidthStr;
    if s.width() <= width {
        return s.into();
    }
    if width == 0 {
        return String::new();
    }
    let mut start = 0;
    let mut end = s.len();
    let mut space = width - 1;
    let mut front = true;
    while space > 0 {
        let remaining = &s[start..end];
        let edge = |left| {
            if left {
                remaining.graphemes(true).next()
            } else {
                remaining.graphemes(true).next_back()
            }
        };
        let Some(g) = edge(front).filter(|g| g.width() <= space).or_else(|| {
            front = !front;
            edge(front).filter(|g| g.width() <= space)
        }) else {
            break;
        };
        space -= g.width();
        if front {
            start += g.len()
        } else {
            end -= g.len()
        }
        front = !front;
    }
    format!("{}…{}", &s[..start], &s[end..])
}

pub fn fold(s: &str) -> String {
    s.to_lowercase()
        .replace('á', "a")
        .replace('é', "e")
        .replace('í', "i")
        .replace('ó', "o")
        .replace('ú', "u")
}

#[cfg(test)]
mod tests {
    use super::*;

    use ratatui::{Terminal, backend::TestBackend, style::Modifier};

    #[test]
    fn query_keeps_tail_and_cursor_in_the_last_visible_cells() {
        use unicode_width::UnicodeWidthStr;
        assert_eq!(input_line("> ", "abcdef", 7), "> …def▏");
        assert_eq!(input_line("> ", "abc界e\u{301}", 7), "> …界e\u{301}▏");
        for w in 1..=140 {
            let line = input_line(" Buscar tarea · ", &"界x".repeat(80), w);
            assert!(line.ends_with('▏') && line.width() <= usize::from(w));
        }
    }

    #[test]
    fn truncation_respects_terminal_cells_and_graphemes() {
        assert_eq!(middle("e\u{301}xample.cs", 5), "e\u{301}x…cs");
        assert_eq!(middle("界面.cs", 5), "界…cs");
        assert_eq!(middle("界abc界", 2), "…");
        assert_eq!(middle("file", 0), "");
    }
    #[test]
    fn only_the_focused_selection_uses_the_selection_fill() {
        let mut terminal = Terminal::new(TestBackend::new(24, 5)).unwrap();
        terminal
            .draw(|f| {
                for (y, style) in [theme().section, theme().focus_label, theme().header]
                    .into_iter()
                    .enumerate()
                {
                    f.render_widget(
                        Paragraph::new("panel").style(style),
                        Rect::new(0, y as u16, 24, 1),
                    );
                }
                list_row(f, Rect::new(0, 3, 24, 1), "one", theme().panel, true, false);
                list_row(f, Rect::new(0, 4, 24, 1), "two", theme().panel, true, true);
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        assert_eq!(
            buf.content
                .iter()
                .filter(|c| Some(c.bg) == theme().selected.bg)
                .count(),
            24
        );
        assert_eq!(buf[(0, 3)].symbol(), "·");
        assert_eq!(buf[(0, 4)].symbol(), ">");
        assert!(buf[(0, 2)].modifier.contains(Modifier::UNDERLINED));
        assert!(buf[(0, 4)].modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn focused_header_and_selected_row_remain_distinct() {
        let mut terminal = Terminal::new(TestBackend::new(16, 2)).unwrap();
        terminal
            .draw(|frame| {
                header(frame, Rect::new(0, 0, 16, 1), '▤', "Árbol", true);
                row(
                    frame,
                    Rect::new(0, 1, 16, 1),
                    "main.rs",
                    theme().panel,
                    true,
                );
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        assert_ne!(buf[(0, 0)].bg, buf[(0, 1)].bg);
        assert_eq!(Some(buf[(15, 1)].bg), theme().selected.bg);
        assert_eq!(buf[(0, 0)].symbol(), ">");
        assert_eq!(buf[(0, 1)].symbol(), ">");
        assert!(!buf[(0, 0)].modifier.contains(Modifier::REVERSED));
        assert!(buf[(15, 1)].modifier.contains(Modifier::BOLD));
    }
}
