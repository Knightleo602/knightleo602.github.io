use crate::app::Screens;

#[derive(Debug, Default, PartialEq, Copy, Clone)]
pub enum EventResult {
    Exit,
    Clicked,
    ChangeScreen(Screens),
    #[default]
    Noop,
}

impl EventResult {
    #[inline]
    pub fn clicked(self) -> bool {
        self == EventResult::Clicked
    }
}
