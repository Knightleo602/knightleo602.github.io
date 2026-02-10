use crate::action::EventResult;
use crate::component::button::TextButton;
use crate::component::home::home_component::HomeComponent;
use crate::component::projects::projects_component::ProjectsComponent;
use crate::component::util::{center_horizontally, center_vertically, end};
use crate::component::Component;
use crate::effect_runner::EffectRunner;
use ratatui::layout::{Constraint, Direction, Flex, Layout};
use ratatui::prelude::Rect;
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, BorderType, Borders};
use ratatui::Frame;
use ratzilla::event::{KeyCode, KeyEvent, MouseEvent};
use std::cmp::PartialEq;
use std::io;
use strum::{Display, EnumCount, EnumIter};

pub const BG_COLOR: Color = Color::Rgb(19, 21, 27);
pub const FG_COLOR: Color = Color::Rgb(200, 220, 255);
const SELECTED_COLOR: Color = Color::Rgb(200, 200, 255);
const UNSELECTED_COLOR: Color = Color::Rgb(120, 150, 200);
pub(super) const LINK_COLOR: Color = Color::Rgb(102, 138, 204);

const SWITCH_TABS_LABEL: &str = "Use left and right arrow keys to switch screens";

#[derive(Debug, EnumIter, Display, EnumCount, PartialEq, Copy, Clone)]
pub enum Screens {
    Home,
    Projects,
}

impl Screens {
    pub fn index(&self) -> usize {
        *self as usize
    }
}

pub struct App {
    current_screen: Screens,
    component: Box<dyn Component>,
    transition_effect_runner: Option<(EffectRunner, Screens)>,
    home_btn: TextButton<'static>,
    projects_btn: TextButton<'static>,
}

impl App {
    pub fn new() -> io::Result<Self> {
        let selected_style = Style::default().fg(FG_COLOR);
        let hovered_block = Block::default()
            .style(Style::default().fg(UNSELECTED_COLOR))
            .borders(Borders::TOP | Borders::LEFT | Borders::RIGHT);
        let default_block = Block::default()
            .style(Style::default().fg(UNSELECTED_COLOR));
        let selected_block = hovered_block.clone()
            .style(selected_style);
        let mut home_btn = TextButton::new_with_text("Home".to_string())
            .with_selected_block(selected_block.clone())
            .with_default_block(default_block.clone())
            .with_hovered_block(hovered_block.clone());
        let projects_btn = TextButton::new_with_text("Projects".to_string())
            .with_selected_block(selected_block)
            .with_default_block(default_block)
            .with_hovered_block(hovered_block);
        home_btn.select();
        Ok(Self {
            current_screen: Screens::Home,
            component: Box::new(HomeComponent),
            transition_effect_runner: None,
            home_btn,
            projects_btn,
        })
    }

    pub(crate) fn receive_input_event(
        &mut self,
        key_event: &KeyEvent,
    ) {
        match key_event.code {
            KeyCode::Right => {
                self.next_screen();
                return;
            }
            KeyCode::Left => {
                self.previous_screen();
                return;
            }
            _ => {}
        };
        self.component.receive_input_event(key_event);
    }

    pub(crate) fn receive_mouse_event(
        &mut self,
        mouse_event: &MouseEvent,
    ) {
        if self.home_btn.receive_mouse_event(mouse_event).clicked() {
            self.change_screen(Screens::Home);
            return;
        }
        if self.projects_btn.receive_mouse_event(mouse_event).clicked() {
            self.change_screen(Screens::Projects);
            return;
        }
        let child_result = self.component.receive_mouse_event(mouse_event);
        match child_result {
            EventResult::Exit => self.go_home(),
            EventResult::ChangeScreen(screens) => self.change_screen(screens),
            _ => {}
        }
    }

    pub(crate) fn render(&mut self, frame: &mut Frame, rect: Rect) {
        let style = Style::default().bg(BG_COLOR).fg(FG_COLOR);
        let bg_color_block = Block::default().style(style);
        let label_area = end(rect, Constraint::Length(6));
        let label = Text::raw(SWITCH_TABS_LABEL).centered();
        frame.render_widget(label, label_area);
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Double);
        let center_layout = center_horizontally(rect, Constraint::Length(75));
        let center_layout = center_vertically(center_layout, Constraint::Percentage(69));
        let [tab_layout, content_layout] = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(2),
                Constraint::Max(self.current_screen.height()),
            ])
            .areas(center_layout);
        let inner_content = block.inner(content_layout);
        frame.render_widget(bg_color_block, rect);
        frame.render_widget(block, content_layout);
        self.component.render(frame, inner_content);
        let tab_layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length(10),
                Constraint::Length(18)
            ])
            .flex(Flex::Start)
            .split(tab_layout);
        self.home_btn.render(frame, tab_layout[0]);
        self.projects_btn.render(frame, tab_layout[1]);
        self.process_transition(frame, content_layout);
    }

    fn process_transition(&mut self, frame: &mut Frame, area: Rect) {
        if let Some((transition_effect, destination)) = &mut self.transition_effect_runner {
            let running = transition_effect.process(frame, area);
            if !running {
                if *destination == self.current_screen {
                    self.transition_effect_runner = None;
                } else {
                    self.current_screen = *destination;
                    self.start_entrance_transition();
                }
            }
        }
    }

    fn start_entrance_transition(&mut self) {
        match self.current_screen {
            Screens::Home => {
                self.home_btn.select();
                self.projects_btn.unselect();
                let effect = EffectRunner::transition_enter(true);
                self.transition_effect_runner = Some((effect, Screens::Home));
                self.component = Box::new(HomeComponent)
            }
            Screens::Projects => {
                self.home_btn.unselect();
                self.projects_btn.select();
                let effect = EffectRunner::transition_enter(false);
                self.transition_effect_runner = Some((effect, Screens::Projects));
                self.component = Box::new(ProjectsComponent)
            }
        };
    }

    fn start_exit_transition(&mut self, going_to_screen: Screens) {
        match going_to_screen {
            Screens::Home => {
                let runner = EffectRunner::transition_exit(true);
                self.transition_effect_runner = Some((runner, Screens::Home));
            }
            Screens::Projects => {
                let runner = EffectRunner::transition_exit(false);
                self.transition_effect_runner = Some((runner, Screens::Projects));
            }
        }
    }

    fn change_screen(&mut self, screen: Screens) {
        if self.current_screen != screen && !self.transition_effect_runner.as_ref().is_some_and(|(_, destination)| *destination == screen) {
            self.start_exit_transition(screen);
        }
    }

    fn next_screen(&mut self) {
        let next = match self.current_screen {
            Screens::Home => Screens::Projects,
            Screens::Projects => return,
        };
        self.change_screen(next);
    }

    fn previous_screen(&mut self) {
        let next = match self.current_screen {
            Screens::Home => return,
            Screens::Projects => Screens::Home,
        };
        self.change_screen(next);
    }

    fn go_home(&mut self) {
        self.change_screen(Screens::Home);
    }
}

impl Screens {
    fn title(self, selected: Screens) -> Line<'static> {
        let line = Line::raw(self.to_string())
            .centered();
        if self == selected {
            line.italic()
        } else {
            line
        }
    }

    fn height(self) -> u16 {
        match self {
            Screens::Home => 22,
            Screens::Projects => 34
        }
    }
}