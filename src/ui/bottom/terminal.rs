use super::shell::Shell;
use crate::i18n::tr;
use crate::ui;
use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Block, Paragraph},
};
pub(super) fn render(shell: &mut Shell, f: &mut Frame, area: Rect, focused: bool) {
    shell.area = area;
    if area.is_empty() {
        return;
    }
    f.render_widget(Block::default().style(ui::theme().panel), area);
    let hint = if focused { tr("Esc volver") } else { "Alt+J" };
    let title = match shell.title() {
        Some(name) if !name.is_empty() => format!("Terminal · {name}"),
        _ => "Terminal".into(),
    };
    let width = if area.width >= 28 {
        area.width - 3
    } else {
        area.width
    };
    let caption = if width >= 36 {
        format!(
            "{}   {hint}",
            ui::middle(&title, width as usize - hint.len() - 5)
        )
    } else {
        ui::middle(&title, width.saturating_sub(2) as usize)
    };
    ui::header(
        f,
        Rect::new(area.x, area.y, width, 1),
        '›',
        &caption,
        focused,
    );
    let body = Rect::new(area.x, area.y + 1, area.width, area.height - 1);
    match shell.screen() {
        Err(status) => {
            let label = if status.is_empty() {
                tr("Clic o Alt+J para iniciar")
            } else {
                status
            };
            f.render_widget(
                Paragraph::new(format!("  {label}")).style(ui::theme().secondary),
                body,
            );
        }
        Ok(grid) => {
            f.render_widget(grid, body);
            if focused && grid.cursor.0 < body.width && grid.cursor.1 < body.height {
                f.set_cursor_position((body.x + grid.cursor.0, body.y + grid.cursor.1));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn inactive_shell_shows_the_start_hint_and_clears_hidden_bounds() {
        let mut term = Terminal::new(TestBackend::new(80, 6)).unwrap();
        let mut shell = Shell::default();
        let area = Rect::new(0, 1, 80, 5);
        term.draw(|f| render(&mut shell, f, area, false)).unwrap();
        assert_eq!(shell.area, area);
        let buf = term.backend().buffer();
        let line: String = (0..80).map(|x| buf[(x, 2)].symbol()).collect();
        assert!(line.contains("Clic o Alt+J para iniciar"));
        term.draw(|f| render(&mut shell, f, Rect::default(), false))
            .unwrap();
        assert!(shell.area.is_empty());
    }
}
