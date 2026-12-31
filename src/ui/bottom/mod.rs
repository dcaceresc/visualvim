//! Output, problems, debugger and terminal share a single panel.
use crate::i18n::tr;
mod inspection;
mod problems;
mod shell;
mod terminal;
use crate::ui::{self, Focus};
use inspection::Inspection;
use problems::Problems;
use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Paragraph},
};

fn build_summary(out: &crate::core::dotnet::runner::Output) -> Line<'static> {
    let theme = ui::theme();
    let warnings = out.problems.len().saturating_sub(out.errors);
    let errors = if out.errors == 1 {
        "error"
    } else {
        tr("errores")
    };
    let notices = if warnings == 1 { "aviso" } else { tr("avisos") };
    let lines = if out.lines.len() == 1 {
        tr("línea")
    } else {
        tr("líneas")
    };
    Line::from(vec![
        Span::styled(
            format!(" × {} {errors} ", out.errors),
            if out.errors == 0 {
                theme.run
            } else {
                theme.error
            },
        ),
        Span::styled(format!(" ! {warnings} {notices} "), theme.warning),
        Span::styled(format!(" · {} {lines}", out.lines.len()), theme.secondary),
    ])
}

#[derive(Default, Clone, Copy, PartialEq)]
pub enum Bottom {
    #[default]
    Hidden,
    Output,
    Terminal,
}

#[derive(Default)]
pub struct Panel {
    pub bottom: Bottom,
    pub bottom_area: Rect,
    pub focus: bool,
    pub problems: Problems,
    pub selected: Option<usize>,
    pub offset: usize,
    pub panel: Rect,
    pub show_logs: bool,
    pub inspection: Inspection,
    pub shell: shell::Shell,
}

impl Panel {
    pub fn visible(&self) -> bool {
        self.bottom != Bottom::Hidden
    }
    pub fn render(
        &mut self,
        frame: &mut Frame,
        focus: Focus,
        output: &crate::core::dotnet::runner::Shared,
        sizes: crate::ui::layout::Sizes,
    ) {
        let area = frame.area();
        let h = sizes.bottom;
        self.panel = Rect::default();
        self.shell.area = Rect::default();
        self.bottom_area = Rect::default();
        if h > 0 && self.visible() {
            let y = area.height - 1 - h;
            let focused = matches!(
                focus,
                Focus::Problems | Focus::Output | Focus::Variables | Focus::Stack
            );
            let mut bounds = Rect::new(0, y, area.width, h);
            if ui::framed(area.width, area.height) {
                bounds = ui::inset(bounds);
                ui::outline(frame, bounds, focused || focus == Focus::Terminal);
            }
            self.bottom_area = bounds;
            if self.bottom == Bottom::Terminal {
                terminal::render(&mut self.shell, frame, bounds, focus == Focus::Terminal);
            } else {
                let out = output.lock().unwrap();
                let inspecting = out.debug.paused && !self.show_logs;
                let Rect {
                    x,
                    y,
                    width,
                    height,
                } = bounds;
                self.panel = Rect::new(x, y + 1, width, height - 1);
                if !out.debug.paused && !self.problems.visible(&out) && self.panel.height >= 4 {
                    self.panel.height -= 1;
                    let footer = Rect::new(x, self.panel.bottom(), width, 1);
                    let theme = ui::theme();
                    frame.render_widget(Block::default().style(theme.bar), footer);
                    frame.render_widget(build_summary(&out), footer);
                }
                let count = self.panel.height as usize;
                if inspecting || (out.debug.paused && !self.problems.visible(&out)) {
                    self.inspection
                        .render(frame, bounds, &out.debug, focus, self.show_logs);
                } else {
                    let title_width = if width >= 28 { width - 3 } else { width };
                    self.problems
                        .header(frame, Rect::new(x, y, title_width, 1), &out, focus);
                    frame.render_widget(Block::default().style(ui::theme().panel), self.panel);
                }
                if !inspecting && self.problems.visible(&out) {
                    self.problems.render(frame, self.panel, &out, focused);
                } else if !inspecting {
                    if out.lines.is_empty() {
                        frame.render_widget(
                            Paragraph::new(tr("  F6 Tareas · Ctrl+Mayús+B Compilar"))
                                .style(ui::theme().secondary),
                            self.panel,
                        );
                    }
                    let last = out.lines.len().saturating_sub(1);
                    let selected = self.selected.unwrap_or(last).min(last);
                    self.offset = if self.selected.is_none() {
                        out.lines.len().saturating_sub(count)
                    } else {
                        self.offset
                            .min(selected)
                            .max((selected + 1).saturating_sub(count))
                            .min(out.lines.len().saturating_sub(count))
                    };
                    for (i, entry) in out.lines.iter().enumerate().skip(self.offset).take(count) {
                        let line = entry.text.as_str();
                        let style = if entry.diagnostic.as_ref().is_some_and(|d| d.warning) {
                            ui::theme().warning
                        } else if entry.stderr || entry.diagnostic.is_some() {
                            ui::theme().error
                        } else if line.starts_with("$ dotnet ") {
                            ui::theme().accent
                        } else if line.starts_with(tr("Finalizado · 0")) {
                            ui::theme().run
                        } else if line.starts_with(tr("Falló ·"))
                            || line.starts_with(tr("Error de proceso ·"))
                        {
                            ui::theme().error
                        } else {
                            ui::theme().panel
                        };
                        ui::list_row(
                            frame,
                            Rect::new(x, y + 1 + (i - self.offset) as u16, width, 1),
                            line,
                            style,
                            i == selected && (focused || self.selected.is_some()),
                            focused,
                        );
                    }
                }
            }
        }
    }
}
