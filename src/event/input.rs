use crossterm::event::{
    Event, KeyCode as Key, KeyEventKind, KeyModifiers as Mods, MouseButton, MouseEventKind as Mouse,
};
use rmpv::Value;

fn modifiers(m: Mods) -> String {
    let mut result = String::new();
    for (flag, code) in [
        (Mods::CONTROL, "C-"),
        (Mods::ALT, "A-"),
        (Mods::SHIFT, "S-"),
    ] {
        if m.contains(flag) {
            result.push_str(code);
        }
    }
    result
}

pub fn translate(event: Event) -> Option<(&'static str, Vec<Value>)> {
    match event {
        Event::Resize(w, h) => Some((
            "nvim_ui_try_resize",
            vec![w.max(1).into(), h.saturating_sub(1).max(1).into()],
        )),
        Event::Paste(s) => Some(("nvim_paste", vec![s.into(), true.into(), (-1).into()])),
        Event::Key(k) if k.kind != KeyEventKind::Release => {
            let mut mods = k.modifiers;
            let name = match k.code {
                Key::Null => {
                    mods.insert(Mods::CONTROL);
                    "Space".into()
                }
                Key::Char(' ') if mods.contains(Mods::CONTROL) => "Space".into(),
                Key::Char(ch) => {
                    mods.remove(Mods::SHIFT);
                    if ch == '<' {
                        "lt".into()
                    } else {
                        ch.to_string()
                    }
                }
                Key::BackTab => {
                    mods.insert(Mods::SHIFT);
                    "Tab".into()
                }
                Key::F(n) => format!("F{n}"),
                Key::Enter => "CR".into(),
                Key::Esc => "Esc".into(),
                Key::Backspace => "BS".into(),
                Key::Delete => "Del".into(),
                Key::Tab
                | Key::Up
                | Key::Down
                | Key::Left
                | Key::Right
                | Key::Home
                | Key::End
                | Key::PageUp
                | Key::PageDown
                | Key::Insert => format!("{:?}", k.code),
                _ => return None,
            };
            let input = if mods.is_empty() && name.chars().count() == 1 {
                name
            } else {
                format!("<{}{name}>", modifiers(mods))
            };
            Some(("nvim_input", vec![input.into()]))
        }
        Event::Mouse(m) => {
            let button = |b| match b {
                MouseButton::Left => "left",
                MouseButton::Right => "right",
                MouseButton::Middle => "middle",
            };
            let (button, action) = match m.kind {
                Mouse::Down(b) => (button(b), "press"),
                Mouse::Up(b) => (button(b), "release"),
                Mouse::Drag(b) => (button(b), "drag"),
                Mouse::ScrollUp => ("wheel", "up"),
                Mouse::ScrollDown => ("wheel", "down"),
                _ => return None,
            };
            Some((
                "nvim_input_mouse",
                vec![
                    button.into(),
                    action.into(),
                    modifiers(m.modifiers).into(),
                    0.into(),
                    m.row.into(),
                    m.column.into(),
                ],
            ))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEvent;

    #[test]
    fn literal_and_modified_keys() {
        for (key, mods, expected) in [
            (Key::Char('<'), Mods::SHIFT, "<lt>"),
            (Key::Char('Ñ'), Mods::SHIFT, "Ñ"),
            (Key::Null, Mods::NONE, "<C-Space>"),
            (Key::F(5), Mods::SHIFT, "<S-F5>"),
        ] {
            let (_, args) = translate(Event::Key(KeyEvent::new(key, mods))).unwrap();
            assert_eq!(args[0].as_str(), Some(expected));
        }
    }
}
