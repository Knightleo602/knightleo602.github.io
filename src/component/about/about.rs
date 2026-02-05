use crate::component::Component;
use ratatui::layout::Rect;
use ratatui::Frame;

#[derive(Default)]
pub struct AboutComponent {}

impl Component for AboutComponent {
    fn render(&mut self, frame: &mut Frame, rect: Rect) {}
}