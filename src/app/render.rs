use super::App;
use crate::{
    ui::bars,
    ui::{self, Focus},
};
use ratatui::{DefaultTerminal, Frame};
use std::io;

impl App {
    pub(super) fn draw(
        &mut self,
        terminal: &mut DefaultTerminal,
        was_lazygit: bool,
    ) -> io::Result<()> {
        if self.lazygit.active() {
            let mut result = Ok(());
            terminal.draw(|frame| {
                result = self.lazygit.render(frame);
                bars::Status {
                    mode: &self.grid.mode,
                    document: self.document.as_ref(),
                    branch: self.guide.branch.as_deref(),
                    query: None,
                    header: false,
                    panel_visible: true,
                }
                .render(
                    frame,
                    &self.tasks,
                    &self.selector,
                    Focus::Lazygit,
                    self.tasks.runner.session(),
                );
                ui::theme().finish(frame.buffer_mut());
            })?;
            match result {
                Ok(()) => return Ok(()),
                Err(e) => {
                    self.nav.warning = Some(format!("Lazygit: {e}"));
                    self.lazygit.close();
                }
            }
        }
        if was_lazygit {
            self.guide.refresh_git();
            self.nav.tree.refresh();
            self.editor
                .send(None, "nvim_command", vec!["silent! checktime".into()])?;
        }
        let previous_size = (self.editor_size.width, self.editor_size.height);

        terminal.draw(|frame| self.render(frame))?;
        if (self.editor_size.width, self.editor_size.height) != previous_size {
            self.editor.send(
                None,
                "nvim_ui_try_resize",
                vec![
                    self.editor_size.width.max(1).into(),
                    self.editor_size.height.max(1).into(),
                ],
            )?;
        }
        self.tasks.view.shell.sync(&self.root, &self.tx);

        Ok(())
    }

    fn render(&mut self, frame: &mut Frame) {
        // Resize events can trail the backend during a drag. Use one actual
        // frame size for the grid, borders, panels and mouse targets.
        let area = frame.area();
        self.dimensions = (area.width, area.height);
        let sizes = self
            .panels
            .view(self.dimensions, &self.nav.tree, &self.tasks);
        self.editor_size = self.nav.layout(self.dimensions, sizes);
        if self.nav.tree.area.is_empty() {
            self.nav.tree.focus = false;
        }
        if sizes.bottom == 0 {
            self.tasks.release_focus();
        }

        let focus = self.focus();
        self.editor_size = self.symbols.bar(
            frame,
            self.editor_size,
            self.prefs["navigation"] == true
                && !self.guide.welcome
                && !self.nav.tree.area.intersects(self.nav.editor),
        );
        let rect = self.editor_size.intersection(area);
        frame.render_widget(&self.grid, rect);
        self.codemap.render(
            frame,
            &mut self.editor_size,
            self.prefs["codemap"] == true
                && !self.guide.welcome
                && !self.nav.tree.area.intersects(self.nav.editor),
            !focus.modal() && !self.recovery.open(),
        );
        let session = self.bars.render(
            frame,
            &self.tasks,
            &self.selector,
            focus,
            bars::Status {
                mode: &self.grid.mode,
                document: self.document.as_ref(),
                branch: self.guide.branch.as_deref(),
                query: self.nav.query_text(),
                header: self.editor_size.y > 0,
                panel_visible: sizes.bottom > 0,
            },
        );
        if let Some(msg) = &self.nav.warning {
            self.bars.warning(frame, msg, focus, &self.grid.mode);
        }
        // A floating tree covers part of the editor on narrow terminals.
        // Its rows must never share a mouse target with a welcome link.
        let mut home = rect;
        if rect.intersects(self.nav.tree.area) {
            home.width = home.width.min(self.nav.tree.area.x.saturating_sub(home.x));
        }
        self.guide.home(frame, home, focus);
        self.nav.render(frame, focus, self.guide.welcome);
        self.tasks.render(frame, focus, session, sizes);
        self.panels
            .buttons(frame, self.nav.tree.area, self.tasks.view.bottom_area);
        self.panels
            .render(frame, self.nav.tree.area, sizes, focus.modal());
        if self.guide.page().is_none() {
            self.nav.refresh_choices(
                &self.symbols,
                &self.tasks,
                &self.panels,
                &self.selector,
                &self.menu,
            );
            self.nav.render_search(frame, &self.symbols);
            self.selector.render(
                frame,
                (!self.guide.welcome
                    && !self.recovery.open()
                    && !self.grid.busy
                    && focus == Focus::Editor
                    && self.grid.cursor.1 < rect.height
                    && self.grid.cursor.0 < rect.width)
                    .then_some((
                        self.grid.cursor.0.saturating_add(rect.x),
                        self.grid.cursor.1.saturating_add(rect.y),
                    )),
            );
        }
        self.guide.render(frame);
        self.picker.render(frame);
        self.options.render(frame);
        self.symbols.popup(frame, rect);
        self.bars
            .dropdown(frame, &self.menu, &self.tasks, &self.panels);
        self.pointer.render(
            frame.buffer_mut(),
            session,
            focus,
            self.bars
                .controls()
                .chain(self.panels.controls())
                .chain(self.nav.document_controls())
                .chain(self.nav.search_controls())
                .chain(self.guide.controls())
                .chain(self.picker.controls())
                .chain(self.options.controls())
                .chain(self.symbols.controls()),
        );
        self.github.render(frame);
        self.files.render(frame);
        self.recovery.render(frame);
        ui::theme().finish(frame.buffer_mut());
    }
}
