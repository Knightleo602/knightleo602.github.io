use crate::action::EventResult;
use ratatui::layout::Rect;
use ratatui::Frame;
use ratzilla::event::{KeyEvent, MouseEvent};

pub mod home;
pub mod util;
pub mod button;
pub mod about;
pub mod projects;

pub trait Component {
    fn receive_input_event(&mut self, key_event: &KeyEvent) -> EventResult {
        let _ = key_event;
        EventResult::default()
    }
    fn receive_mouse_event(&mut self, mouse_event: &MouseEvent) -> EventResult {
        let _ = mouse_event;
        EventResult::default()
    }
    fn render(&mut self, frame: &mut Frame, rect: Rect);
}



