use ratzilla::event::{KeyCode, KeyEvent};

pub const UP_KEY: KeyCode = KeyCode::Up;
pub const DOWN_KEY: KeyCode = KeyCode::Down;
pub const LEFT_KEY: KeyCode = KeyCode::Left;
pub const RIGHT_KEY: KeyCode = KeyCode::Right;
pub const ENTER_KEY: KeyCode = KeyCode::Enter;
pub const ESCAPE_KEY: KeyCode = KeyCode::Esc;
pub const TAB_KEY: KeyCode = KeyCode::Tab;

pub fn key_event_to_string(key_event: &KeyEvent) -> String {
    let key_code = map_key_code_to_string(&key_event.code);
    let mut modifiers = Vec::with_capacity(3);
    if key_event.ctrl {
        modifiers.push("ctrl");
    }
    if key_event.shift {
        modifiers.push("shift");
    }
    if key_event.alt {
        modifiers.push("alt");
    }
    let mut key = modifiers.join("-");
    if !key.is_empty() {
        key.push('-');
    }
    key.push_str(&key_code);
    key
}

fn map_key_code_to_string(code: &KeyCode) -> String {
    match code {
        KeyCode::Backspace => "backspace".to_string(),
        KeyCode::Enter => "enter".to_string(),
        KeyCode::Left => "".to_string(),
        KeyCode::Right => "".to_string(),
        KeyCode::Up => "".to_string(),
        KeyCode::Down => "".to_string(),
        KeyCode::Home => "home".to_string(),
        KeyCode::End => "end".to_string(),
        KeyCode::PageUp => "pageup".to_string(),
        KeyCode::PageDown => "pagedown".to_string(),
        KeyCode::Tab => "tab".to_string(),
        KeyCode::Delete => "delete".to_string(),
        KeyCode::F(c) => format!("f{c}"),
        KeyCode::Char(' ') => "space".to_string(),
        KeyCode::Char(c) => c.to_string(),
        KeyCode::Esc => "esc".to_string(),
        KeyCode::Unidentified => String::new(),
    }
}
