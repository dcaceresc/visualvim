//! Build Ratatui styles and Neovim highlight groups from the same palette.
use ratatui::{
    buffer::Buffer,
    style::{Color, Modifier, Style},
};
use serde_json_lenient::{Value, json};
use std::{cell::Cell, sync::LazyLock};
mod picker;
pub use picker::Picker;

static VS: LazyLock<Value> = LazyLock::new(|| {
    serde_json_lenient::from_str(include_str!("../../../assets/colors/visualstudio.json"))
        .expect("invalid Visual Studio palette")
});

static TUI: LazyLock<Value> = LazyLock::new(|| {
    let mut palette = VS.clone();
    let overrides: Value =
        serde_json_lenient::from_str(include_str!("../../../assets/colors/visualstudio-tui.json"))
            .expect("invalid Visual Studio TUI palette");
    palette
        .as_object_mut()
        .unwrap()
        .extend(overrides.as_object().unwrap().clone());
    palette
});

pub fn tui() -> bool {
    CURRENT.get() == Choice::Tui
}

static THEMES: LazyLock<[Theme; 5]> = LazyLock::new(|| {
    let monochrome = std::env::var_os("NO_COLOR").is_some_and(|s| !s.is_empty());
    [
        Theme::studio(&TUI, monochrome),
        Theme::new(LIGHT, monochrome),
        Theme::new(HIGH_CONTRAST, monochrome),
        Theme::new(DARK, monochrome),
        Theme::studio(&VS, monochrome),
    ]
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Choice {
    Tui,
    Light,
    HighContrast,
    Dark,
    VisualStudio,
}

// Only the UI thread renders or changes a theme. Styles live for the entire process.
thread_local! {
    static CURRENT: Cell<Choice> = const { Cell::new(Choice::Tui) };
}

pub fn active() -> &'static Theme {
    &THEMES[CURRENT.get() as usize]
}

pub fn editor_config() -> String {
    let background = if CURRENT.get() == Choice::Light {
        "light"
    } else {
        "dark"
    };
    let mut groups = active().editor_highlights();
    let studio = tui() || CURRENT.get() == Choice::VisualStudio;
    if studio {
        for (name, attrs) in (if tui() { &TUI } else { &VS }).as_object().unwrap() {
            groups[name] = attrs.clone();
        }
        if active().monochrome {
            for name in ["Visual", "Search", "CurSearch"] {
                groups[name]["reverse"] = true.into();
            }
        }
    }
    if active().monochrome {
        // With no border or background color the menu would merge with code.
        for group in ["Pmenu", "PmenuKind", "PmenuExtra", "PmenuMatch"] {
            groups[group]["reverse"] = true.into();
        }
        for group in ["PmenuSel", "PmenuKindSel", "PmenuExtraSel", "PmenuMatchSel"] {
            groups[group]["reverse"] = true.into();
            groups[group]["underline"] = true.into();
        }
    }
    json!({"background":background,"studio":studio,"tui":tui(),"groups":groups}).to_string()
}

#[derive(Clone, Copy)]
struct Palette {
    canvas: Color,
    panel: Color,
    bar: Color,
    status: Color,
    retained: Color,
    hover: Color,
    paused: Color,
    text: Color,
    muted: Color,
    accent: Color,
    success: Color,
    warning: Color,
    error: Color,
}

const DARK: Palette = Palette {
    canvas: Color::Rgb(20, 22, 27),
    panel: Color::Rgb(25, 31, 42),
    bar: Color::Rgb(30, 39, 53),
    status: Color::Rgb(35, 62, 68),
    retained: Color::Rgb(35, 53, 71),
    hover: Color::Rgb(50, 73, 96),
    paused: Color::Rgb(60, 50, 37),
    text: Color::Rgb(224, 226, 234),
    muted: Color::Rgb(146, 158, 177),
    accent: Color::Rgb(143, 212, 241),
    success: Color::Rgb(148, 232, 188),
    warning: Color::Rgb(255, 205, 125),
    error: Color::Rgb(255, 157, 148),
};

const LIGHT: Palette = Palette {
    canvas: Color::Rgb(255, 255, 255),
    panel: Color::Rgb(245, 245, 245),
    bar: Color::Rgb(236, 236, 240),
    status: Color::Rgb(216, 233, 248),
    retained: Color::Rgb(217, 233, 249),
    hover: Color::Rgb(201, 222, 245),
    paused: Color::Rgb(255, 241, 196),
    text: Color::Rgb(30, 30, 30),
    muted: Color::Rgb(80, 91, 104),
    accent: Color::Rgb(0, 89, 157),
    success: Color::Rgb(20, 97, 52),
    warning: Color::Rgb(128, 70, 0),
    error: Color::Rgb(173, 27, 51),
};

const HIGH_CONTRAST: Palette = Palette {
    canvas: Color::Rgb(0, 0, 0),
    panel: Color::Rgb(8, 8, 8),
    bar: Color::Rgb(21, 21, 21),
    status: Color::Rgb(0, 28, 48),
    retained: Color::Rgb(0, 35, 67),
    hover: Color::Rgb(21, 47, 65),
    paused: Color::Rgb(48, 39, 0),
    text: Color::Rgb(255, 255, 255),
    muted: Color::Rgb(214, 214, 214),
    accent: Color::Rgb(102, 237, 255),
    success: Color::Rgb(128, 255, 150),
    warning: Color::Rgb(255, 237, 89),
    error: Color::Rgb(255, 147, 147),
};

pub struct Theme {
    pub editor: Style,
    pub panel: Style,
    pub bar: Style,
    pub status: Style,
    pub branch: Style,
    pub framework: Style,
    pub building: Style,
    pub debugging: Style,
    pub header: Style,
    pub focus_label: Style,
    pub section: Style,
    pub retained: Style,
    pub secondary: Style,
    pub accent: Style,
    pub run: Style,
    pub warning: Style,
    pub error: Style,
    pub selected: Style,
    pub hover: Style,
    pub pressed: Style,
    pub current: Style,
    pub focused_tab: Style,
    pub inactive_tab: Style,
    pub conflict: Style,
    paused_line: Style,
    monochrome: bool,
}

impl Theme {
    pub fn mode(&self, name: &str) -> Style {
        if self.monochrome {
            return self.section.add_modifier(Modifier::REVERSED);
        }
        let group = match name {
            "INSERT" => "VisualVimInsert",
            "VISUAL" | "SELECT" => "VisualVimVisual",
            "REPLACE" => "VisualVimReplace",
            "COMMAND" => "VisualVimCommand",
            _ => "VisualVimBadge",
        };
        let color = |key: &str| TUI[group][key].as_str().unwrap().parse::<Color>().unwrap();
        Style::new()
            .fg(color("fg"))
            .bg(color("bg"))
            .add_modifier(Modifier::BOLD)
    }

    fn studio(palette: &Value, monochrome: bool) -> Self {
        let style = |name: &str| {
            let color = |key: &str| {
                palette[name][key]
                    .as_str()
                    .map(|hex| hex.parse::<Color>().expect("invalid Visual Studio RGB"))
            };
            let mut result = Style::new();
            if let Some(fg) = color("fg") {
                result = result.fg(fg);
            }
            if let Some(bg) = color("bg") {
                result = result.bg(bg);
            }
            result
        };
        let bold = Modifier::BOLD;
        let emphasis = if monochrome {
            bold | Modifier::REVERSED
        } else {
            bold
        };
        let focus = style("VisualVimFocus");
        let status = style("StatusLine");
        let bar = style("TabLineFill");
        let retained = style("Pmenu");
        Self {
            editor: style("Normal"),
            panel: style("NormalFloat"),
            bar,
            status,
            retained,
            monochrome,
            branch: focus.patch(style("VisualVimBranch")),
            framework: bar.patch(style("VisualVimFramework")),
            building: focus,
            debugging: style("VisualVimDebug"),
            header: focus.add_modifier(bold | Modifier::UNDERLINED),
            focus_label: status.patch(style("VisualVimBadge")).add_modifier(bold),
            section: style("StatusLineNC").add_modifier(bold),
            secondary: Style::new().fg(style("TabLine").fg.unwrap()),
            accent: Style::new().fg(bar.fg.unwrap()),
            run: style("VisualVimRun"),
            warning: style("DiagnosticWarn"),
            error: style("DiagnosticError"),
            selected: style("PmenuSel").add_modifier(emphasis),
            hover: style("VisualVimHover").add_modifier(Modifier::UNDERLINED),
            pressed: style("VisualVimPressed").add_modifier(emphasis),
            current: retained.add_modifier(bold),
            focused_tab: style("TabLineSel").add_modifier(bold | Modifier::UNDERLINED),
            inactive_tab: style("TabLine"),
            conflict: style("Search").add_modifier(emphasis),
            paused_line: style("VisualVimPausedLine").add_modifier(Modifier::UNDERLINED),
        }
    }

    fn new(p: Palette, monochrome: bool) -> Self {
        let editor = Style::new().fg(p.text).bg(p.canvas);
        let panel = editor.bg(p.panel);
        let bar = editor.bg(p.bar);
        let status = editor.bg(p.status);
        let retained = editor.bg(p.retained);
        let current = retained.fg(p.accent).add_modifier(Modifier::BOLD);
        let emphasis = if monochrome {
            Modifier::BOLD | Modifier::REVERSED
        } else {
            Modifier::BOLD
        };
        let selected = Style::new()
            .fg(p.canvas)
            .bg(p.accent)
            .add_modifier(emphasis);
        Self {
            editor,
            panel,
            bar,
            status,
            branch: current,
            framework: bar,
            building: status,
            debugging: status,
            header: current.add_modifier(Modifier::UNDERLINED),
            retained,
            current,
            selected,
            monochrome,
            focus_label: status.add_modifier(Modifier::BOLD),
            section: bar.add_modifier(Modifier::BOLD),
            secondary: Style::new().fg(p.muted),
            accent: Style::new().fg(p.accent),
            run: Style::new().fg(p.success),
            warning: Style::new().fg(p.warning),
            error: Style::new().fg(p.error),
            hover: editor.bg(p.hover).add_modifier(Modifier::UNDERLINED),
            pressed: selected,
            focused_tab: current.add_modifier(Modifier::UNDERLINED),
            inactive_tab: panel.fg(p.muted),
            conflict: Style::new()
                .fg(p.canvas)
                .bg(p.warning)
                .add_modifier(emphasis),
            // Preserve the syntax foreground on the suspended line.
            paused_line: Style::new().bg(p.paused).add_modifier(Modifier::UNDERLINED),
        }
    }

    // The final grid can also contain syntax and plugin colors supplied by Neovim.
    pub fn finish(&self, buf: &mut Buffer) {
        if self.monochrome {
            for cell in &mut buf.content {
                cell.fg = Color::Reset;
                cell.bg = Color::Reset;
            }
        }
    }

    fn editor_highlights(&self) -> Value {
        let bold = |style: Style| style.add_modifier(Modifier::BOLD);
        let active_match = self.selected.add_modifier(Modifier::UNDERLINED);
        let mut groups = json!({});
        for (name, style) in [
            ("Normal", self.editor),
            ("Comment", self.secondary),
            ("SignColumn", self.editor),
            ("EndOfBuffer", self.secondary),
            ("LineNr", self.secondary),
            ("CursorLineNr", bold(self.accent)),
            ("NormalFloat", self.panel),
            ("FloatBorder", self.panel.patch(self.accent)),
            ("Pmenu", self.panel),
            ("PmenuSel", self.selected),
            ("PmenuBorder", self.panel.patch(self.secondary)),
            ("PmenuKind", self.panel.patch(self.accent)),
            ("PmenuKindSel", self.selected),
            ("PmenuExtra", self.panel.patch(self.secondary)),
            ("PmenuExtraSel", self.selected),
            ("PmenuMatch", bold(self.accent)),
            ("PmenuMatchSel", self.selected),
            ("Visual", self.selected),
            ("Search", self.conflict),
            ("CurSearch", active_match),
            ("IncSearch", active_match),
            ("DiagnosticError", self.error),
            ("DiagnosticWarn", self.warning),
            ("DiagnosticInfo", self.accent),
            ("DiagnosticHint", self.run),
            ("VisualVimPending", bold(self.warning)),
            ("VisualVimBreakpoint", bold(self.error)),
            ("VisualVimPause", bold(self.warning)),
            ("VisualVimPausedLine", self.paused_line),
        ] {
            groups[name] = highlight(style);
        }
        groups
    }
}

fn highlight(style: Style) -> Value {
    let mut attrs = json!({});
    for (key, color) in [("fg", style.fg), ("bg", style.bg)] {
        if let Some(color) = color {
            attrs[key] = color.to_string().into();
        }
    }
    for (key, flag) in [
        ("bold", Modifier::BOLD),
        ("underline", Modifier::UNDERLINED),
        ("reverse", Modifier::REVERSED),
    ] {
        if style.add_modifier.contains(flag) {
            attrs[key] = true.into();
        }
    }
    attrs
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;
    fn luminance(color: Color) -> f64 {
        let Color::Rgb(r, g, b) = color else {
            panic!("expected RGB")
        };
        let linear = |channel: u8| {
            let c = f64::from(channel) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
    }

    fn check_contrast(a: Color, b: Color, minimum: f64) {
        let x = luminance(a) + 0.05;
        let y = luminance(b) + 0.05;
        assert!(x.max(y) / x.min(y) >= minimum, "{a} on {b}");
    }

    #[test]
    fn mode_badges_are_distinct_and_readable() {
        let theme = Theme::studio(&TUI, false);
        let mut backgrounds = Vec::new();
        for name in ["NORMAL", "INSERT", "VISUAL", "REPLACE", "COMMAND"] {
            let style = theme.mode(name);
            check_contrast(style.fg.unwrap(), style.bg.unwrap(), 4.5);
            assert!(!backgrounds.contains(&style.bg));
            backgrounds.push(style.bg);
        }
        assert!(
            Theme::studio(&TUI, true)
                .mode("INSERT")
                .add_modifier
                .contains(Modifier::REVERSED)
        );
    }

    #[test]
    fn default_tui_contrast_and_editor_colors() {
        assert_eq!(CURRENT.get(), Choice::Tui);
        let t = Theme::studio(&TUI, false);
        assert_eq!(t.editor.bg, Some(Color::from_u32(0x0c0f16)));
        for style in [
            t.editor,
            t.panel,
            t.bar,
            t.focused_tab,
            t.inactive_tab,
            t.header,
            t.selected,
            t.status,
            t.branch,
            t.framework,
            t.focus_label,
            t.hover,
            t.pressed,
            t.retained,
            t.editor.patch(t.paused_line),
        ] {
            check_contrast(style.fg.unwrap(), style.bg.unwrap(), 4.5);
        }
        for bg in [t.editor, t.panel, t.bar] {
            for fg in [t.secondary, t.accent, t.run, t.warning, t.error] {
                check_contrast(fg.fg.unwrap(), bg.bg.unwrap(), 4.5);
            }
        }
    }

    #[test]
    fn syntax_contrast_survives_current_line_and_debug_pause() {
        for group in [
            "Keyword",
            "Conditional",
            "String",
            "Type",
            "Function",
            "Number",
            "Operator",
            "Delimiter",
            "Identifier",
            "Comment",
            "@lsp.type.parameter",
            "@lsp.type.property",
        ] {
            let fg = TUI[group]["fg"].as_str().unwrap().parse().unwrap();
            for surface in ["Normal", "CursorLine", "VisualVimPausedLine"] {
                let bg = TUI[surface]["bg"].as_str().unwrap().parse().unwrap();
                check_contrast(fg, bg, 4.5);
            }
        }
    }

    #[test]
    fn classic_matches_visual_studio_dark() {
        let t = Theme::studio(&VS, false);
        for (style, bg) in [
            (t.editor, 0x1e1e1e),
            (t.bar, 0x1f1f1f),
            (t.panel, 0x1f1f1f),
            (t.selected, 0x3d3d3d),
            (t.status, 0x424242),
            (t.building, 0x403582),
            (t.debugging, 0x861b2d),
            (t.hover, 0x4d4d4d),
            (t.pressed, 0x333333),
        ] {
            assert_eq!(style.bg, Some(Color::from_u32(bg)));
            check_contrast(style.fg.unwrap(), style.bg.unwrap(), 4.5);
        }
        for surface in [t.status, t.building, t.debugging] {
            check_contrast(t.accent.fg.unwrap(), surface.bg.unwrap(), 4.5);
        }
        assert_eq!(VS["csType"]["link"], "Keyword");
    }

    #[test]
    fn palette_preserves_text_contrast_in_both_directions() {
        for (palette, minimum) in [(DARK, 4.5), (LIGHT, 4.5), (HIGH_CONTRAST, 7.0)] {
            let t = Theme::new(palette, false);
            check_contrast(palette.muted, palette.canvas, 6.6);
            for background in [t.panel, t.bar, t.editor] {
                for foreground in [t.secondary, t.accent, t.run, t.warning, t.error] {
                    check_contrast(foreground.fg.unwrap(), background.bg.unwrap(), minimum);
                }
            }
            for style in [
                t.editor,
                t.panel,
                t.bar,
                t.current,
                t.status,
                t.retained,
                t.section,
                t.focused_tab,
                t.inactive_tab,
                t.focus_label,
                t.hover,
                t.pressed,
                t.conflict,
                t.selected,
                t.status.patch(t.accent),
                t.editor.patch(t.paused_line),
            ] {
                check_contrast(style.fg.unwrap(), style.bg.unwrap(), minimum);
            }
        }
    }

    #[test]
    fn editor_groups_follow_palette_changes_without_overriding_syntax() {
        let p = Palette {
            accent: Color::Rgb(1, 2, 3),
            paused: Color::Rgb(4, 5, 6),
            ..DARK
        };
        let t = Theme::new(p, false);
        let groups = t.editor_highlights();
        for name in ["PmenuSel", "Visual"] {
            assert_eq!(groups[name], highlight(t.selected));
            assert_eq!(groups[name]["bg"], "#010203");
        }
        for name in ["CurSearch", "IncSearch"] {
            assert_eq!(groups[name]["bg"], "#010203");
            assert_eq!(groups[name]["underline"], true);
        }
        assert_eq!(groups["CursorLineNr"]["fg"], "#010203");
        assert_eq!(
            groups["VisualVimPausedLine"],
            json!({"bg":"#040506","underline":true})
        );
        assert_eq!(groups["Normal"], highlight(t.editor));
        assert_eq!(groups["Pmenu"], highlight(t.panel));
        assert_eq!(groups["Search"], highlight(t.conflict));
        assert!(groups.get("Keyword").is_none());
    }

    #[test]
    fn monochrome_preserves_semantic_marks_and_ignores_rgb_collisions() {
        for palette in [DARK, LIGHT, HIGH_CONTRAST] {
            let t = Theme::new(palette, true);
            let mut buf = Buffer::empty(Rect::new(0, 0, 9, 1));
            for (cell, style) in buf.content.iter_mut().zip([
                t.selected,
                t.pressed,
                t.conflict,
                t.hover,
                t.focused_tab,
                t.paused_line,
                t.focus_label,
                t.editor.bg(palette.accent),
                t.editor.bg(palette.warning),
            ]) {
                cell.set_style(style);
            }
            t.finish(&mut buf);
            for (i, cell) in buf.content.iter().enumerate() {
                assert_eq!((cell.fg, cell.bg), (Color::Reset, Color::Reset));
                assert_eq!(cell.modifier.contains(Modifier::REVERSED), i < 3);
                assert_eq!(
                    cell.modifier.contains(Modifier::UNDERLINED),
                    (3..6).contains(&i)
                );
            }
            let groups = t.editor_highlights();
            for name in ["Visual", "Search", "IncSearch", "CurSearch", "PmenuSel"] {
                assert_eq!(groups[name]["reverse"], true);
            }
        }
    }
}
