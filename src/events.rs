use ratzilla::event::{KeyEvent, MouseEvent};

pub enum Event {
    Render,
    Tick,
    Exit,
    Resize(u16, u16),
    Key(KeyEvent),
    Mouse(MouseEvent),
}
