use crate::app::LINK_COLOR;
use ratatui::layout::{Constraint, Flex, Layout, Rect};
use ratatui::prelude::Modifier;
use ratatui::style::Stylize;
use ratatui::text::Span;

pub fn center_horizontally(area: Rect, constraint: Constraint) -> Rect {
    let [area] = Layout::horizontal([constraint])
        .flex(Flex::Center)
        .areas(area);
    area
}

pub fn center_vertically(area: Rect, constraint: Constraint) -> Rect {
    let [area] = Layout::vertical([constraint])
        .flex(Flex::Center)
        .areas(area);
    area
}

pub fn center(area: Rect) -> Rect {
    center_constrain(area, Constraint::Percentage(50))
}

pub fn center_constrain(area: Rect, constraint: Constraint) -> Rect {
    let area = center_horizontally(area, constraint);
    center_vertically(area, constraint)
}

pub fn end(area: Rect, constraint: Constraint) -> Rect {
    let [area] = Layout::default()
        .constraints([constraint])
        .flex(Flex::End)
        .areas(area);
    area
}

pub fn create_link(url: &'_ str) -> Span<'_> {
    Span::raw(url)
        .add_modifier(Modifier::SLOW_BLINK)
        .underlined()
        .fg(LINK_COLOR)
        .bold()
}

pub trait SelectableComponent {
    fn selectable(self) -> Self;
}

impl<'a, T: Stylize<'a, T>> SelectableComponent for T {
    fn selectable(self) -> Self {
        self.light_yellow()
    }
}