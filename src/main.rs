use crate::app::App;
#[cfg(feature = "debug")]
use log::Level;
use ratatui::backend::Backend;
use ratatui::Terminal;
use ratzilla::backend::webgl2::WebGl2BackendOptions;
use ratzilla::{CanvasBackend, DomBackend, WebGl2Backend, WebRenderer};
use std::cell::RefCell;
use std::{io, rc::Rc};

pub mod action;
mod app;
mod component;
pub mod events;
pub mod input;
mod effect_runner;

fn main() -> io::Result<()> {
    #[cfg(feature = "debug")]
    console_log::init_with_level(Level::Debug).unwrap();
    let options = WebGl2BackendOptions::default()
        .enable_hyperlinks();
    match WebGl2Backend::new_with_options(options) {
        Ok(backend) => {
            let t = Terminal::new(backend)?;
            run_app(t)
        }
        Err(_) => {
            match CanvasBackend::new() {
                Ok(backend) => {
                    let t = Terminal::new(backend)?;
                    run_app(t)
                }
                Err(_) => {
                    let t = Terminal::new(DomBackend::new()?)?;
                    run_app(t)
                }
            }
        }
    }
}

fn run_app<B: Backend + 'static>(terminal: Terminal<B>) -> io::Result<()> {
    let state = Rc::new(RefCell::new(App::new()?));
    let event_state = Rc::clone(&state);
    terminal.on_key_event(move |key_event| {
        event_state.borrow_mut().receive_input_event(&key_event);
    });
    let event_state = Rc::clone(&state);
    terminal.on_mouse_event(move |mouse_event| {
        event_state.borrow_mut().receive_mouse_event(&mouse_event);
    });
    let render_state = Rc::clone(&state);
    terminal.draw_web(move |frame| {
        render_state.borrow_mut().render(frame, frame.area());
    });
    Ok(())
}
