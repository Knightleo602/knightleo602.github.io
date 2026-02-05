use crate::action::EventResult;
use crate::component::home::home_component::HomeComponent;
use crate::component::projects::projects_component::ProjectsComponent;
use crate::component::util::{center_horizontally, center_vertically, end};
use crate::component::Component;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::prelude::Rect;
use ratatui::style::{Color, Style, Stylize};
use ratatui::symbols::merge::MergeStrategy;
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, BorderType, Borders, Tabs};
use ratatui::Frame;
use ratzilla::event::{KeyCode, KeyEvent, MouseEvent};
use std::cmp::PartialEq;
use std::io;
use strum::{Display, EnumCount, EnumIter, IntoEnumIterator};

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
}

impl App {
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            current_screen: Screens::Home,
            component: Box::new(HomeComponent),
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
            .merge_borders(MergeStrategy::Exact)
            .border_type(BorderType::Double);
        let center_layout = center_horizontally(rect, Constraint::Percentage(50));
        let center_layout = center_vertically(center_layout, Constraint::Percentage(65));
        let [tab_layout, content_layout] = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Max(self.current_screen.height()),
            ])
            .areas(center_layout);
        frame.render_widget(bg_color_block, rect);
        let inner_content = block.inner(content_layout);
        frame.render_widget(block, content_layout);
        self.component.render(frame, inner_content);
        let selected_tab = self.current_screen.index();
        let titles = Screens::iter().map(move |screen| {
            screen.title(self.current_screen)
        });
        let highlight_style = Style::default().fg(SELECTED_COLOR);
        let unselected_style = Style::default().fg(UNSELECTED_COLOR);
        let tabs = Tabs::new(titles)
            .style(unselected_style)
            .highlight_style(highlight_style)
            .select(selected_tab)
            .padding("", "")
            .divider(" ");
        frame.render_widget(tabs, tab_layout);
    }

    fn change_screen(&mut self, screen: Screens) {
        if self.current_screen == screen {
            return;
        }
        self.current_screen = screen;
        self.component = match self.current_screen {
            Screens::Home => Box::new(HomeComponent),
            Screens::Projects => Box::new(ProjectsComponent)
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
            Screens::Projects => 45
        }
    }
}