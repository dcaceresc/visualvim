// Local search results use the same modal, selection and pointer revisions as rg.
use super::{Control, Key, Navigation, Search, ui};
use crate::{
    bars::Menu, event::pointer::Outcome, layout::Panels, selector::Selector, symbols::Symbols,
    tasks::Tasks,
};
use crossterm::event::{Event, KeyEventKind};
use ratatui::{Frame, layout::Rect};
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Files,
    Text,
    Symbols,
    Commands,
}

impl Mode {
    pub fn local(self) -> bool {
        matches!(self, Self::Symbols | Self::Commands)
    }
    pub fn cycle(self, back: bool) -> Self {
        let modes = [Self::Files, Self::Text, Self::Symbols, Self::Commands];
        modes[(self as usize + if back { 3 } else { 1 }) % 4]
    }
}

#[derive(PartialEq)]
pub struct Choice {
    pub name: String,
    pub detail: String,
    pub action: Control,
    pub enabled: bool,
}

impl Navigation {
    // Resolve before normal dispatch so a command behaves exactly like its menu entry.
    pub fn resolve_search(&mut self, event: &Event, outcome: Outcome) -> Outcome {
        let Some(s) = self.search.as_mut() else {
            return outcome;
        };
        let index = match outcome {
            Outcome::Activate(Control::Result(rev, _)) if rev != self.revision => {
                return Outcome::Consume;
            }
            Outcome::Activate(Control::Mode(mode)) => {
                if mode != s.mode {
                    s.mode = mode;
                    self.query();
                }
                return Outcome::Consume;
            }
            Outcome::Activate(Control::Result(_, i)) if s.mode.local() => i,
            Outcome::Pass
                if s.mode.local()
                    && matches!(event,Event::Key(k) if k.code==Key::Enter && k.kind!=KeyEventKind::Release) =>
            {
                s.index
            }
            _ => return outcome,
        };
        let Some(choice) = s.choices.get(index).filter(|c| c.enabled) else {
            return Outcome::Consume;
        };
        let action = choice.action;
        self.search = None;
        Outcome::Activate(action)
    }

    pub fn refresh_choices(
        &mut self,
        symbols: &Symbols,
        tasks: &Tasks,
        panels: &Panels,
        selector: &Selector,
        menu: &Menu,
    ) {
        let Some(s) = self.search.as_mut() else {
            return;
        };
        let mut choices = match s.mode {
            Mode::Commands => {
                let named = self
                    .tabs
                    .iter()
                    .any(|t| t.active && !t.path.as_os_str().is_empty());
                let mut commands = menu.commands(tasks, panels, selector, symbols);
                for c in &mut commands {
                    c.enabled &= match c.action {
                        Control::Task(8) => named,
                        Control::Group("previous" | "next" | "hide" | "equal") => self.groups > 1,
                        Control::Home(Key::Char('o')) => !self.tabs.is_empty(),
                        _ => true,
                    };
                }
                commands
            }
            Mode::Symbols => {
                if s.symbol_version == Some(symbols.version) {
                    return;
                }
                s.symbol_version = Some(symbols.version);
                symbols.choices()
            }
            _ => return,
        };
        let term = ui::fold(s.term.trim());
        if !term.is_empty() {
            choices.retain(|c| {
                let text = ui::fold(&format!("{} {}", c.name, c.detail));
                term.split_whitespace().all(|word| text.contains(word))
            });
        }
        if choices != s.choices || s.mode == Mode::Symbols {
            self.revision += 1;
            // A server response may reorder the local symbols under the cursor.
            s.index = s
                .choices
                .get(s.index)
                .and_then(|old| {
                    choices
                        .iter()
                        .position(|c| c.name == old.name && c.detail == old.detail)
                })
                .unwrap_or(0);
            s.offset = 0;
            s.choices = choices;
        }
        s.status = if s.mode == Mode::Symbols && !symbols.available() {
            "Sin símbolos en este documento"
        } else {
            "Sin resultados"
        }
        .into();
    }
}

impl Search {
    pub fn len(&self) -> usize {
        if self.mode.local() {
            self.choices.len()
        } else {
            self.hits.len()
        }
    }

    pub fn render_choices(&mut self, f: &mut Frame, revision: u64) {
        let width = self.bounds.width.saturating_sub(2) as usize;
        for (i, c) in self
            .choices
            .iter()
            .enumerate()
            .skip(self.offset)
            .take(self.bounds.height as usize)
        {
            let rect = Rect::new(
                self.bounds.x,
                self.bounds.y + (i - self.offset) as u16,
                self.bounds.width,
                1,
            );
            let suffix = if c.enabled {
                c.detail.clone()
            } else {
                format!("No disponible  {}", c.detail)
            };
            let suffix = ui::middle(&suffix, width.saturating_sub(8));
            let name = ui::middle(&c.name, width.saturating_sub(suffix.width() + 1));
            let gap = width.saturating_sub(name.width() + suffix.width());
            let style = if c.enabled {
                ui::theme().panel
            } else {
                ui::theme().secondary
            };
            ui::row(
                f,
                rect,
                &format!("{name}{}{suffix}", " ".repeat(gap)),
                style,
                i == self.index,
            );
            if c.enabled {
                self.controls.push((rect, Control::Result(revision, i)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        navigation::Button,
        search::{Hit, Preview, Results},
        workspace::Workspace,
    };
    use crossterm::event::{KeyEvent, KeyModifiers};
    use rmpv::Value;

    #[test]
    fn switching_modes_cancels_pending_enter_preview_and_late_results() {
        let root = tempfile::tempdir().unwrap();
        let (tx, _) = std::sync::mpsc::sync_channel(1);
        let mut nav = Navigation::new(root.path().into(), tx);
        let mut tasks = Tasks::new();
        nav.button(Button::Files, &mut tasks);
        let old = nav.revision;
        for key in [Key::Enter, Key::BackTab] {
            nav.handle(
                &Event::Key(KeyEvent::new(key, KeyModifiers::NONE)),
                &mut tasks,
            );
        }
        nav.preview(Preview {
            revision: old,
            index: 0,
            rows: vec![(1, "viejo".into())],
        });
        let hit = Hit {
            path: "old.txt".into(),
            line: 1,
            column: 0,
            matched_text: String::new(),
            label: "old".into(),
        };
        assert!(
            nav.results(Results {
                id: old,
                items: Ok(vec![hit])
            })
            .is_none()
        );
        let s = nav.search.unwrap();
        assert_eq!(s.mode, Mode::Commands);
        assert!(!s.enter_pending && s.hits.is_empty() && s.preview.is_none());
    }

    #[test]
    fn refreshed_symbols_keep_selection_but_reject_the_previous_click() {
        let root = tempfile::tempdir().unwrap();
        let (tx, _) = std::sync::mpsc::sync_channel(1);
        let selector = Selector::new(Workspace::discover(root.path()).unwrap(), tx.clone());
        let mut nav = Navigation::new(root.path().into(), tx);
        let mut tasks = Tasks::new();
        let panels = Panels::default();
        let mut symbols = Symbols::default();
        nav.button(Button::Text, &mut tasks);
        let tab = Event::Key(KeyEvent::new(Key::Tab, KeyModifiers::NONE));
        nav.handle(&tab, &mut tasks);
        let symbol = |name: &str, line: u64| {
            Value::Array(vec![
                "Método".into(),
                name.into(),
                line.into(),
                line.into(),
                0.into(),
                line.into(),
            ])
        };
        let update = |rows| Value::Array(vec![1.into(), 2.into(), Value::Array(rows), 1.into()]);
        symbols.update(&update(vec![symbol("Save", 8)]));
        nav.refresh_choices(&symbols, &tasks, &panels, &selector, &Menu::default());
        let old = nav.revision;
        symbols.update(&update(vec![symbol("Load", 4), symbol("Save", 8)]));
        nav.refresh_choices(&symbols, &tasks, &panels, &selector, &Menu::default());
        let stale = Outcome::Activate(Control::Result(old, 0));
        assert_eq!(nav.resolve_search(&tab, stale), Outcome::Consume);
        assert_eq!(nav.search.unwrap().index, 1);
    }
}
