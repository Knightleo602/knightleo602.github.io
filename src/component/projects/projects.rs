use crate::action::EventResult;
use crate::component::util::create_link;
use crate::component::Component;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, ToLine};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Wrap};
use ratatui::Frame;
use ratzilla::event::{KeyCode, KeyEvent};
use tui_scrollview::ScrollViewState;

type Project = (&'static str, &'static str, &'static str);

const DESCRIPTION: &str = r#"
These are a few of my favorite projects I have worked over the years, some may be very old, but I still really like them.
"#;

const GUITARINO: Project = (
    " Guitarino ",
    "My very first big project, a game using Arduino where you must press the button at the correct moment as the light moves down. Similar to the video game GuitarHero.",
    "https://github.com/Knightleo602/Guitarino"
);

const TICTACTOE: Project = (
    " Rust TicTacToe ",
    "Terminal TicTacToe in Rust that implements an AI that's unbeatable, can play with itself and in any board configuration.",
    "https://github.com/TrabalhosPUCPR/Rust-TicTacToe"
);

const TEXTI: Project = (
    " Texti ",
    "A simple terminal text editor written in Rust",
    "https://github.com/Knightleo602/texti"
);

const DESEJO_DIVINO: Project = (
    " Desejo Divino ",
    "A RPG Roguelike text game written in Java with Java Swing UI",
    "https://github.com/TrabalhosPUCPR/RPGRoguelike"
);

const MINESWEEPER: Project = (
    " Minesweeper ",
    "Classic Mineweeper game written in C with UI using GTK",
    "https://github.com/TrabalhosPUCPR/MineSweeper"
);

const OTHERS: &str = r#"
Check out other projects I have here:
"#;

const N_PROJECTS: usize = 5;
const PROJECTS: [Project; N_PROJECTS] = [GUITARINO, TICTACTOE, TEXTI, DESEJO_DIVINO, MINESWEEPER];

#[derive(Default)]
pub struct ProjectsComponent {
    scroll_view_state: ScrollViewState,
}

impl Component for ProjectsComponent {
    fn receive_input_event(&mut self, key_event: &KeyEvent) -> EventResult {
        match key_event.code {
            KeyCode::Up => self.scroll_view_state.scroll_up(),
            KeyCode::Down => self.scroll_view_state.scroll_down(),
            _ => {}
        };
        EventResult::Noop
    }

    fn render(&mut self, frame: &mut Frame, rect: Rect) {
        let layouts: [Rect; N_PROJECTS + 2] = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(2),
                Constraint::Length(5),
                Constraint::Length(4),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(5),
            ])
            .horizontal_margin(1)
            .spacing(1)
            .areas(rect);
        let paragraph = Paragraph::new(DESCRIPTION).wrap(Wrap { trim: true });
        frame.render_widget(paragraph, layouts[0]);
        for (i, project) in PROJECTS.into_iter().enumerate() {
            render(project, frame, layouts[i + 1]);
        }
        let link1 = create_link("https://github.com/Knightleo602?tab=repositories");
        let link2 = create_link("https://github.com/TrabalhosPUCPR");
        let line1 = Line::from(link1);
        let line2 = Line::from(link2);
        let block = Block::default()
            .borders(Borders::TOP)
            .title_top(" Others ".to_line().centered())
            .border_type(BorderType::HeavyTripleDashed);
        let paragraph = Paragraph::new(vec![OTHERS.into(), line1, line2])
            .block(block)
            .wrap(Wrap { trim: true });
        frame.render_widget(paragraph, layouts[N_PROJECTS + 1]);
    }
}

fn render(project: Project, frame: &mut Frame, rect: Rect) {
    let line_title = Line::raw(project.0).centered();
    let block = Block::default()
        .borders(Borders::TOP)
        .title_top(line_title)
        .border_type(BorderType::HeavyTripleDashed);
    let line_dec = Line::raw(project.1);
    let span = create_link(project.2);
    let line_link = Line::from(span);
    let paragraph = Paragraph::new(vec![line_dec, line_link])
        .wrap(Wrap { trim: true })
        .block(block);
    frame.render_widget(paragraph, rect);
}