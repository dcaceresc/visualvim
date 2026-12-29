use super::*;
use rmpv::Value;

pub struct Document {
    position: String,
    indent: String,
    format: String,
}

impl Document {
    pub fn parse(data: &Value) -> Option<Self> {
        let line = data[0].as_u64()?;
        let column = data[1].as_u64()?;
        let kind = if data[2].as_bool()? {
            "Espacios"
        } else {
            "Tab"
        };
        let size = data[3].as_u64()?;
        Some(Self {
            position: format!(" Ln {line}, Col {column} "),
            indent: format!("│ {kind}: {size} "),
            format: format!("│ {} │ {} ", data[4].as_str()?, data[5].as_str()?),
        })
    }
}

pub struct Status<'a> {
    pub mode: &'a str,
    pub document: Option<&'a Document>,
    pub branch: Option<&'a str>,
    pub query: Option<&'a str>,
    pub header: bool,
    pub panel_visible: bool,
}

fn take(area: &mut Rect, width: usize, right: bool) -> Rect {
    let width = width.min(area.width as usize) as u16;
    area.width -= width;
    let x = if right { area.right() } else { area.x };
    if !right {
        area.x += width;
    }
    Rect::new(x, area.y, width, 1)
}

impl Status<'_> {
    pub(super) fn render(
        &self,
        bars: &mut Bars,
        f: &mut Frame,
        tasks: &Tasks,
        selector: &Selector,
        focus: Focus,
        session: Session,
    ) {
        let area = f.area();
        let theme = ui::theme();
        let status = if session.building || matches!(session.action, Some(Action::Build)) {
            theme.building
        } else if matches!(session.action, Some(Action::Debug | Action::Attach(_))) {
            theme.debugging
        } else {
            theme.status
        };
        let mut left = Rect::new(0, area.height - 1, area.width, 1);
        f.render_widget(Block::default().style(status), left);
        let brand = if area.width >= 100 {
            " VisualVim TUI"
        } else {
            ""
        };
        let badge = format!("{brand} > {} ", focus.label());
        f.render_widget(
            Paragraph::new(badge.as_str()).style(theme.focus_label),
            take(&mut left, badge.width(), true),
        );
        let out = tasks.runner.output.lock().unwrap();
        let show_phase = session.action.is_none() && !self.panel_visible && !out.phase.is_empty();
        let info = if session.paused {
            let line = out
                .debug
                .line
                .map(|l| format!("L{} ", l))
                .unwrap_or_default();
            format!("{line}{}", out.debug.reason)
        } else if show_phase {
            out.phase.clone()
        } else {
            selector.solution_label()
        };
        let urgent = session.paused || show_phase || info.starts_with('⚠');
        drop(out);
        let mode = format!(" {} ", self.mode.to_uppercase());
        let mut budget = (left.width as usize).saturating_sub(mode.width());
        if urgent {
            let message = clip(&info, budget.min(40));
            f.render_widget(
                Paragraph::new(message.as_str()).style(status),
                take(&mut left, message.width(), true),
            );
            budget -= message.width();
        }
        let target = selector.framework();
        if let Some(doc) = self.document {
            // Keep space for Git, the connection indicator and the project before adding file options.
            let reserved = self.branch.map_or(0, |s| s.width().min(12) + 4)
                + " ● Conectado ".width()
                + target.map_or(0, |s| s.width().min(12) + 2);
            let mut details = String::new();
            if doc.position.width() <= budget {
                details.push_str(&doc.position);
                for part in [&doc.indent, &doc.format] {
                    if details.width() + part.width() + reserved > budget {
                        break;
                    }
                    details.push_str(part);
                }
            }
            f.render_widget(
                Paragraph::new(details.as_str()).style(status),
                take(&mut left, details.width(), true),
            );
            budget -= details.width();
        }
        if let Some(name) = self.branch.filter(|_| budget >= 8) {
            let branch = format!(" ⎇ {} ", clip(name, (budget - 4).min(24)));
            bars.button(
                f,
                &mut left,
                &branch,
                theme.branch,
                Hit::Home(KeyCode::Char('g')),
            );
            budget -= branch.width();
        }
        if self.document.is_some() && budget >= 4 {
            let link = if budget >= 13 {
                " ● Conectado "
            } else {
                " ● "
            };
            f.render_widget(
                Paragraph::new(link).style(theme.connected),
                take(&mut left, link.width(), false),
            );
            budget -= link.width();
        }
        if let Some(target) = target.filter(|_| budget >= 8) {
            let label = format!(" {} ", clip(target, (budget - 2).min(24)));
            bars.button(f, &mut left, &label, theme.framework, Hit::Key(2));
        }
        f.render_widget(
            Paragraph::new(mode.as_str()).style(theme.section),
            take(&mut left, mode.width(), false),
        );
        let compact = left.width < 11;
        for (key, full, short) in [
            (6, " F6 Tareas ", " F6 "),
            (4, " F4 Panel ", " F4 "),
            (1, " F1 Árbol ", " F1 "),
            (3, " F3 Archivos ", " F3 "),
            (7, " F7 Texto ", " F7 "),
        ] {
            bars.button(
                f,
                &mut left,
                if compact { short } else { full },
                theme.accent,
                Hit::Key(key),
            );
        }
        if !focus.modal() {
            bars.button(f, &mut left, " Alt+H Ayuda ", theme.accent, Hit::Help);
            bars.button(
                f,
                &mut left,
                " Alt+T Tema ",
                theme.accent,
                Hit::Home(KeyCode::Char('t')),
            );
        }
        if !urgent && info.width() <= left.width as usize {
            f.render_widget(Paragraph::new(info).right_aligned(), left);
        }
    }
}
