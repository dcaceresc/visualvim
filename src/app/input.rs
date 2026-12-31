use super::{App, Update};
use crate::i18n::tr;
use crate::{
    app::tasks::Effect,
    event::{input, pointer},
    ui::{
        Focus, bars,
        dialogs::{guide, recovery},
        editor::navigation,
        theme,
    },
};
use crossterm::event::{self, Event};
use std::io;

impl App {
    pub(super) fn input(&mut self, event: Event, dirty: bool) -> io::Result<Update> {
        let resize = matches!(event, Event::Resize(..));
        if self.files.active() && !resize {
            self.files.handle(event);
        } else if self.next_workspace.is_some() {
            return Ok(Update::Idle);
        } else if self.github.active() && !resize {
            self.github.handle(event, &self.root, &self.tx);
        } else if self.lazygit.active() {
            if !resize {
                if let Err(e) = self.lazygit.input(event) {
                    self.nav.warning = Some(format!("Lazygit: {e}"));
                    self.lazygit.close();
                } else if !dirty {
                    return Ok(Update::Idle);
                }
            }
        } else if self.recovery.open() && !resize {
            if let Some(raw) = self.recovery.handle(event) {
                self.editor.lua(
                    Some(recovery::RESTORE),
                    "return VisualVimRecover(...)",
                    vec![raw.into()],
                )?;
            }
        } else {
            return self.route(event, dirty);
        }
        Ok(Update::Draw)
    }

    fn route(&mut self, mut event: Event, dirty: bool) -> io::Result<Update> {
        if let Some(keys) = self.codemap.handle(&event) {
            if !keys.is_empty() {
                self.nav.tree.focus = false;
                self.tasks.release_focus();
                self.editor.send(None, "nvim_input", vec![keys.into()])?;
            }
            return Ok(Update::Idle);
        }
        let was_captured =
            self.guide.welcome || self.nav.focus().is_some() || self.tasks.captures();
        let before = (self.pointer.visual(), self.panels.highlight());
        let resizing = !self.symbols.open()
            && !self.options.open()
            && self.panels.handle(&event, &mut self.nav.warning);
        let outcome = if resizing {
            pointer::Outcome::Consume
        } else {
            self.pointer.handle(&event, self.tasks.runner.session())
        };
        let was_open = self.menu.open();
        let outcome = if !self.picker.is_open()
            && !self.options.open()
            && !self.symbols.open()
            && self.guide.page().is_none()
            && !self.active_focus().modal()
        {
            self.menu.handle(&event, outcome, &self.tasks)
        } else {
            outcome
        };
        let searching = self.nav.focus() == Some(Focus::Search);
        let outcome = self.nav.resolve_search(&event, outcome);
        let repaint = searching
            || resizing
            || dirty
            || before != (self.pointer.visual(), self.panels.highlight())
            || was_open
            || self.menu.open();
        let hit = match outcome {
            pointer::Outcome::Activate(bars::Hit::Home(key)) => {
                event = guide::Guide::shortcut(key);
                None
            }
            pointer::Outcome::Activate(bars::Hit::Search(key)) => {
                event = Event::Key(event::KeyEvent::new(key, event::KeyModifiers::NONE));
                None
            }
            pointer::Outcome::Activate(hit) => Some(hit),
            _ => None,
        };
        if let Event::Resize(w, h) = event {
            self.dimensions = (w, h);
        } else if outcome == pointer::Outcome::Consume {
            if !repaint {
                return Ok(Update::Idle);
            }
        } else if self.symbols.open() || matches!(hit, Some(bars::Hit::Symbols(_))) {
            if let Some(args) = self.symbols.handle(&event, hit, &mut self.nav.warning) {
                self.nav.tree.focus = false;
                self.tasks.release_focus();
                self.editor
                    .lua(Some(navigation::FILE), "VisualVimJump(...)", args)?;
            }
        } else if self.options.open() || matches!(hit, Some(bars::Hit::Options(_))) {
            if self
                .options
                .handle(&event, hit, &mut self.prefs, &mut self.nav.warning)
            {
                let args = vec![self.prefs.to_string().into(), theme::editor_config().into()];
                self.editor
                    .lua(Some(navigation::FILE), "VisualVimOptions(...)", args)?;
            }
        } else if let Some(changed) = self.picker.handle(
            &event,
            hit,
            self.guide.page().unwrap_or_else(|| self.active_focus()),
            &mut self.nav.warning,
        ) {
            if changed {
                self.editor.lua(
                    None,
                    "VisualVimTheme(...)",
                    vec![theme::editor_config().into()],
                )?;
            }
        } else if let Some(bars::Hit::Layout(action)) = hit {
            self.panels.apply(
                action,
                &mut self.nav.tree,
                &mut self.tasks,
                &mut self.nav.warning,
            );
        } else if let Some(bars::Hit::Group(action)) = hit {
            self.nav.warning = None;
            self.nav.tree.focus = false;
            self.tasks.release_focus();
            if matches!(action, "vertical" | "horizontal") {
                self.guide.welcome = false;
            }
            self.editor.lua(
                Some(navigation::FILE),
                "return VisualVimFile('group', ...)",
                vec![action.into()],
            )?;
        } else if let Some(bars::Hit::Github(view)) = hit {
            self.nav.warning = None;
            self.github.open(view, &self.root, &self.tx);
        } else if hit == Some(bars::Hit::Lazygit)
            || (self.guide.page().is_none()
                && !self.active_focus().modal()
                && matches!(event, Event::Key(k) if k.code == event::KeyCode::Char('g') && k.modifiers == event::KeyModifiers::ALT && k.kind != event::KeyEventKind::Release))
        {
            self.nav.warning = if let Some(issue) = self.menu.lazygit_issue {
                self.guide.refresh_git();
                Some(issue.into())
            } else {
                let size = (
                    self.dimensions.0.max(1),
                    self.dimensions.1.saturating_sub(1).max(1),
                );
                self.lazygit
                    .open(&self.root, &self.tx, size)
                    .err()
                    .map(|e| format!("Lazygit: {e}"))
            };
        } else if let Some(bars::Hit::File(action)) = hit {
            if action.switches() && (self.tasks.runner.active() || self.nav.has_changes()) {
                self.nav.warning = Some(
                    tr("Guarda los cambios y detén las tareas antes de cambiar de proyecto").into(),
                );
            } else {
                self.nav.warning = None;
                self.saving_all = false;
                self.files
                    .start(action, &self.root, self.nav.active_path(), &self.tx);
            }
        } else if !self.guide.handle(&event, self.active_focus()) {
            return self.command(event, hit, searching, repaint || was_captured);
        }
        Ok(Update::Draw)
    }

    fn command(
        &mut self,
        mut event: Event,
        hit: Option<bars::Hit>,
        searching: bool,
        repaint: bool,
    ) -> io::Result<Update> {
        if let Some(bars::Hit::Key(n)) = hit {
            event = Event::Key(event::KeyEvent::new(
                event::KeyCode::F(n),
                event::KeyModifiers::NONE,
            ));
        }
        let shell_allowed = !self.active_focus().modal();
        let toggle_shell = hit == Some(bars::Hit::Shell)
            || matches!(&event,Event::Key(k)
                            if k.code == event::KeyCode::Char('j') && k.modifiers == event::KeyModifiers::ALT
                            && k.kind != event::KeyEventKind::Release);
        let search_key = matches!(&event, Event::Key(k)
                            if matches!(k.code, event::KeyCode::F(3 | 7))
                                || (k.code == event::KeyCode::Char('p')
                                    && k.modifiers == event::KeyModifiers::CONTROL));
        let effect = if shell_allowed && toggle_shell {
            self.nav.tree.focus = false;
            self.tasks.toggle_shell();
            Effect::Draw
        } else if hit == Some(bars::Hit::Output) {
            self.nav.tree.focus = false;
            self.tasks.focus_output();
            Effect::Draw
        } else if hit == Some(bars::Hit::Help) {
            self.guide.help(self.active_focus());
            Effect::Draw
        } else if let Some(bars::Hit::Task(index)) = hit {
            self.nav.tree.focus = false;
            self.tasks.invoke(index, &self.selector)
        } else if let Some(bars::Hit::Document(button)) = hit {
            self.nav.button(button, &mut self.tasks)
        } else if let Some(bars::Hit::Result(revision, index)) = hit {
            self.nav.open_result(revision, index)
        } else if self.selector.is_open() {
            Effect::Editor
        } else if shell_allowed && !search_key && self.tasks.shell_input(&event) {
            if self.tasks.view.shell.focused {
                self.nav.tree.focus = false;
            }
            Effect::Draw
        } else if !self.tasks.modal()
            && let Some(effect) = self.nav.handle(&event, &mut self.tasks)
        {
            effect
        } else {
            self.tasks.handle(&event, &self.selector)
        };
        match effect {
            Effect::Editor if !self.selector.handle(&event, self.dimensions.1) => {
                let forward = if let Event::Mouse(ref mut m) = event {
                    let col = self.codemap.grid_column(m.column, m.row);
                    let inside = self.editor_size.contains((col, m.row).into());
                    if inside {
                        m.column = col - self.editor_size.x;
                        m.row -= self.editor_size.y;
                    }
                    inside
                } else {
                    true
                };
                if forward && let Some((method, params)) = input::translate(event) {
                    self.guide.welcome = false;
                    self.editor.send(None, method, params)?;
                }
                if !repaint {
                    return Ok(Update::Idle);
                }
            }
            Effect::Lua(id, code, args) => {
                if searching {
                    self.nav.tree.focus = false;
                    self.tasks.release_focus();
                }
                self.editor.lua(Some(id), code, args)?;
            }
            _ => {}
        }

        Ok(Update::Draw)
    }
}
