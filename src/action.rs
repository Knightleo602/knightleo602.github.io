use crate::app::Screens;

#[derive(Debug, Default, PartialEq)]
pub enum EventResult {
    Exit,
    ChangeScreen(Screens),
    #[default]
    Noop,
}
