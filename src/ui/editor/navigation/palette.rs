use crate::i18n::tr;
// Local search results use the same modal, selection and pointer revisions as rg.
use super::{Control, Key, Navigation, ui};
use crate::{
    app::tasks::Tasks, event::pointer::Outcome, ui::bars::Menu, ui::dialogs::selector::Selector,
    ui::editor::symbols::Symbols, ui::layout::Panels,
};
use crossterm::event::{Event, KeyEventKind};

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
            tr("Sin símbolos en este documento")
        } else {
            tr("Sin resultados")
        }
        .into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        core::workspace::Workspace,
        core::workspace::search::{Hit, Preview, Results},
        ui::editor::navigation::Button,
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
