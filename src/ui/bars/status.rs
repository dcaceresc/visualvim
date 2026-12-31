use super::*;
use crate::i18n::tr;
use rmpv::Value;

pub struct Document {
    position: String,
    compact: String,
    indent: String,
    format: String,
}

impl Document {
    pub fn parse(data: &Value) -> Option<Self> {
        let line = data[0].as_u64()?;
        let column = data[1].as_u64()?;
        let kind = if data[2].as_bool()? {
            tr("Espacios")
        } else {
            "Tab"
        };
        let size = data[3].as_u64()?;
        Some(Self {
            compact: format!(" {line}:{column} "),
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

pub(super) fn badge(focus: Focus, mode: &str) -> (String, Style) {
    let theme = ui::theme();
    if focus != Focus::Editor {
        return (format!(" > {} ", focus.label()), theme.focus_label);
    }
    let name = match mode {
        "" | "normal" => "NORMAL",
        "cmdline_normal" | "cmdline_insert" | "cmdline_replace" => "COMMAND",
        "visual_select" => "SELECT",
        other => &other.to_uppercase(),
    };
    (format!(" {name} "), theme.mode(name))
}

impl Status<'_> {
    pub fn render(
        &self,
        f: &mut Frame,
        tasks: &Tasks,
        selector: &Selector,
        focus: Focus,
        session: Session,
    ) -> Option<Rect> {
        let area = f.area();
        if area.is_empty() {
            return None;
        }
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
        let (label, style) = badge(focus, self.mode);
        f.render_widget(
            Paragraph::new(label.as_str()).style(style),
            take(&mut left, label.width(), false),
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
        let mut budget = left.width as usize;
        let message = if urgent {
            clip(&info, budget.min(40))
        } else {
            String::new()
        };
        budget -= message.width();
        let target = selector.framework();
        let framework = target.map_or(0, |s| s.width().min(24) + 2);
        let mut branch_rect = None;
        if let Some(target) = target.filter(|_| budget >= framework) {
            let label = format!(" {} ", clip(target, 24));
            f.render_widget(
                Paragraph::new(label.as_str()).style(theme.framework),
                take(&mut left, label.width(), true),
            );
            budget -= label.width();
        }
        let git_space = budget.saturating_sub(self.document.map_or(0, |doc| doc.compact.width()));
        if let Some(name) = self.branch.filter(|_| git_space >= 8) {
            let branch = format!(" ⎇ {} ", ui::middle(name, (git_space - 4).min(24)));
            let rect = take(&mut left, branch.width(), true);
            f.render_widget(Paragraph::new(branch.as_str()).style(theme.branch), rect);
            branch_rect = Some(rect);
            budget -= branch.width();
        }
        if let Some(doc) = self.document {
            let mut details = String::new();
            let position = if doc.position.width() > budget {
                &doc.compact
            } else {
                &doc.position
            };
            if position.width() <= budget {
                details.push_str(position);
                if details.width() + doc.indent.width() + doc.format.width() <= budget {
                    details.push_str(&doc.indent);
                    details.push_str(&doc.format);
                } else if details.width() + doc.format.width() <= budget {
                    details.push_str(&doc.format);
                }
            }
            f.render_widget(
                Paragraph::new(details.as_str()).style(status),
                take(&mut left, details.width(), true),
            );
        }
        if urgent {
            f.render_widget(Paragraph::new(message).style(status), left);
        } else if info.width() <= left.width as usize {
            f.render_widget(Paragraph::new(info).right_aligned(), left);
        }
        branch_rect
    }
}
