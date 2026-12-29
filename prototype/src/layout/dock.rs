use super::{Panels, Sizes};
use crate::{bars::Hit, tasks::Tasks, tree::Tree, ui};
use ratatui::{Frame, layout::Rect, widgets::Paragraph};
use serde_json_lenient::Value;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    TreeSide,
    SwapBottom,
    PinTree,
    PinBottom,
    Zoom,
    Reset,
}

#[derive(Default)]
pub(super) struct Dock {
    pub tree_right: bool,
    pub shell_left: bool,
    pub auto_tree: bool,
    pub auto_bottom: bool,
    zoom: bool,
}

impl Dock {
    pub fn read(data: &Value) -> Self {
        Self {
            tree_right: data["treeRight"] == true,
            shell_left: data["terminalLeft"] == true,
            auto_tree: data["autoTree"] == true,
            auto_bottom: data["autoBottom"] == true,
            zoom: false,
        }
    }
}

pub fn zoom_width(width: u16) -> u16 {
    if width >= 64 { 12 } else { 0 }
}

impl Panels {
    pub fn label(&self, action: Action) -> &'static str {
        match action {
            Action::TreeSide if self.dock.tree_right => "Explorador a la izquierda",
            Action::TreeSide => "Explorador a la derecha",
            Action::SwapBottom if self.dock.shell_left => "Terminal a la derecha",
            Action::SwapBottom => "Terminal a la izquierda",
            Action::PinTree if self.dock.auto_tree => "Fijar explorador",
            Action::PinTree => "Ocultar explorador al salir",
            Action::PinBottom if self.dock.auto_bottom => "Fijar panel inferior",
            Action::PinBottom => "Ocultar panel al salir",
            Action::Zoom if self.dock.zoom => "Restaurar editor",
            Action::Zoom => "Maximizar editor",
            Action::Reset => "Restablecer distribución",
        }
    }

    pub fn apply(
        &mut self,
        action: Action,
        tree: &mut Tree,
        tasks: &mut Tasks,
        warning: &mut Option<String>,
    ) {
        self.cancel();
        match action {
            Action::TreeSide => {
                self.dock.tree_right = !self.dock.tree_right;
                tree.visible = true;
            }
            Action::SwapBottom => {
                self.dock.shell_left = !self.dock.shell_left;
                tasks.show_panel();
            }
            Action::PinTree => {
                self.dock.auto_tree = !self.dock.auto_tree;
                tree.visible = true;
                if self.dock.auto_tree {
                    tree.focus = false;
                }
            }
            Action::PinBottom => {
                self.dock.auto_bottom = !self.dock.auto_bottom;
                tasks.show_panel();
                if self.dock.auto_bottom {
                    tasks.release_focus();
                }
            }
            Action::Reset => {
                self.ratios = Default::default();
                self.dock = Dock::default();
                tree.visible = true;
                tasks.show_panel();
            }
            Action::Zoom => {
                self.dock.zoom = !self.dock.zoom;
                tree.focus = false;
                tasks.release_focus();
                return;
            }
        }
        self.dock.zoom = false;
        self.save(warning);
    }

    pub fn view(&self, size: (u16, u16), tree: &Tree, tasks: &Tasks) -> Sizes {
        let bottom = tasks.visible()
            && (tasks.panel_active()
                || !(self.dock.auto_bottom || self.dock.zoom)
                || tasks.runner.session().paused);
        let mut sizes = self.sizes(size, bottom);
        if (self.dock.auto_tree || self.dock.zoom) && !tree.focus {
            sizes.tree = 0;
        }
        sizes.tree_right = self.dock.tree_right;
        sizes.shell_left = self.dock.shell_left;
        sizes
    }

    pub fn controls(&self) -> impl Iterator<Item = (Rect, Hit)> + '_ {
        self.buttons.iter().copied()
    }

    pub fn buttons(&mut self, f: &mut Frame, editor: Rect, tree: Rect, terminal: Rect) {
        self.buttons.clear();
        let mut button = |rect: Rect, text: &str, action| {
            f.render_widget(Paragraph::new(text).style(ui::theme().bar), rect);
            self.buttons.push((rect, Hit::Layout(action)));
        };
        let width = zoom_width(editor.width);
        if width > 0 && editor.y > 0 {
            let label = if self.dock.zoom {
                " Restaurar "
            } else {
                " ↗ Alt+Z "
            };
            button(
                Rect::new(editor.right() - width, editor.y - 1, width, 1),
                label,
                Action::Zoom,
            );
        }
        if tree.width >= 22 {
            button(
                Rect::new(tree.right() - 6, tree.y, 3, 1),
                if self.dock.auto_tree {
                    " ◇ "
                } else {
                    " ◆ "
                },
                Action::PinTree,
            );
        }
        if terminal.width >= 28 && terminal.height > 0 {
            button(
                Rect::new(terminal.right() - 3, terminal.y, 3, 1),
                if self.dock.auto_bottom {
                    " ◇ "
                } else {
                    " ◆ "
                },
                Action::PinBottom,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace;

    #[test]
    fn zoom_preserves_hidden_panels_and_saved_layout() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("layout.json");
        let mut panels = Panels {
            path: Some(path.clone()),
            ..Default::default()
        };
        let mut tasks = Tasks::new();
        let mut tree = Tree::new(dir.path().to_owned());
        let mut warning = None;
        for action in [
            Action::TreeSide,
            Action::SwapBottom,
            Action::PinTree,
            Action::PinBottom,
        ] {
            panels.apply(action, &mut tree, &mut tasks, &mut warning);
        }
        let data = workspace::read_state(Some(&path));
        let saved = Dock::read(&data);
        assert!(saved.tree_right && saved.shell_left && saved.auto_bottom && saved.auto_tree);
        tree.focus = true;
        assert_eq!(panels.view((140, 40), &tree, &tasks).tree, 32);
        for _ in 0..2 {
            panels.apply(Action::Zoom, &mut tree, &mut tasks, &mut warning);
            let sizes = panels.view((140, 40), &tree, &tasks);
            assert_eq!((sizes.tree, sizes.bottom), (0, 0));
            assert_eq!(workspace::read_state(Some(&path)), data);
        }
        assert!(!panels.dock.zoom);
        panels.apply(Action::Reset, &mut tree, &mut tasks, &mut warning);
        let sizes = panels.view((140, 40), &tree, &tasks);
        assert_eq!((sizes.tree, sizes.bottom), (32, 10));
        assert!(!sizes.tree_right && !sizes.shell_left);
        assert!(warning.is_none());
    }

    #[test]
    fn previous_layout_files_keep_default_docking() {
        let dock =
            Dock::read(&serde_json_lenient::json!({"tree":3000,"bottom":3500,"output":6000}));
        assert!(!dock.tree_right && !dock.shell_left && !dock.auto_tree && !dock.auto_bottom);
    }
}
