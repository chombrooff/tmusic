use crossterm::event::{KeyCode as KbCode, KeyModifiers};

pub fn parse_keybinding(s: &str) -> Vec<(KbCode, KeyModifiers)> {
    let mut bindings = Vec::new();
    for part in s.split(',') {
        let part = part.trim();
        let (code, mods) = if let Some(rest) = part.strip_prefix("Alt+") {
            (parse_keycode(rest), KeyModifiers::ALT)
        } else if let Some(rest) = part.strip_prefix("Ctrl+") {
            (parse_keycode(rest), KeyModifiers::CONTROL)
        } else {
            (parse_keycode(part), KeyModifiers::NONE)
        };
        if let Some(c) = code {
            bindings.push((c, mods));
        }
    }
    bindings
}

fn parse_keycode(s: &str) -> Option<KbCode> {
    match s {
        "Space" => Some(KbCode::Char(' ')),
        "Enter" => Some(KbCode::Enter),
        "Tab" => Some(KbCode::Tab),
        "Backspace" => Some(KbCode::Backspace),
        "Esc" => Some(KbCode::Esc),
        "Left" => Some(KbCode::Left),
        "Right" => Some(KbCode::Right),
        "Up" => Some(KbCode::Up),
        "Down" => Some(KbCode::Down),
        "Home" => Some(KbCode::Home),
        "End" => Some(KbCode::End),
        "Delete" | "Del" => Some(KbCode::Delete),
        "Insert" => Some(KbCode::Insert),
        "PageUp" => Some(KbCode::PageUp),
        "PageDown" => Some(KbCode::PageDown),
        c if c.len() == 1 => {
            let ch = c.chars().next().unwrap();
            Some(KbCode::Char(ch))
        }
        _ => None,
    }
}
