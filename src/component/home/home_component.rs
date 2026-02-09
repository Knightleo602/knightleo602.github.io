use crate::component::util::create_link;
use crate::component::Component;
use ratatui::layout::{Alignment, Constraint, HorizontalAlignment, Layout, Rect, Spacing};
use ratatui::prelude::Direction;
use ratatui::text::Line;
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Wrap};
use ratatui::Frame;

const DESCRIPTION: &str = r#"
Native Android Developer. Experience with Android Views, Compose, Kotlin Multiplatform, Kotlin and Java.

Other tools include React, Rust, IOS, C++, Godot Game Engine and a few others.
"#;
const EXPERIENCE: &str = r#"
- Bachelor Degree in Computer Science - PUCPR (2021-2025)
- Android Developer - Visionnaire (2023-2024)
- System Analyst - Bradesco (2024-Present)
"#;

#[derive(Debug, Default)]
pub struct HomeComponent;

impl Component for HomeComponent {
    fn render(&mut self, frame: &mut Frame, rect: Rect) {
        let [name_area, links_area, description_area, experience_area] = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(4),
                Constraint::Length(10),
                Constraint::Length(5),
            ])
            .margin(1)
            .spacing(Spacing::Overlap(1))
            .areas(rect);
        name_widget(frame, name_area);
        links_widget(frame, links_area);
        description_widget(frame, description_area);
        experience_widget(frame, experience_area);
    }
}

fn name_widget(frame: &mut Frame, area: Rect) {
    let paragraph = Paragraph::new("Leonardo Matthew Knight")
        .centered()
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    frame.render_widget(paragraph, area);
}

fn links_widget(frame: &mut Frame, area: Rect) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .spacing(Spacing::Overlap(1))
        .split(area);
    link_label("Linkedin", "https://www.linkedin.com/in/leonardo-matthew-knight-516542239", frame, layout[0]);
    link_label("Github", "https://github.com/Knightleo602", frame, layout[1]);
}

fn description_widget(frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .title_top(Line::raw(" About ").centered())
        .borders(Borders::TOP)
        .border_type(BorderType::HeavyTripleDashed);
    let paragraph = Paragraph::new(DESCRIPTION)
        .alignment(HorizontalAlignment::Left)
        .block(block)
        .wrap(Wrap { trim: true });
    frame.render_widget(paragraph, area);
}

fn link_label(label: &str, link: &str, frame: &mut Frame, area: Rect) {
    let span = create_link(link);
    let link = Line::from(span);
    let text = Line::from_iter([label, ":"]);
    let [label_area, links_area] = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length((label.len() + 2) as u16),
            Constraint::Fill(1)
        ])
        .areas(area);
    frame.render_widget(text, label_area);
    frame.render_widget(link, links_area);
}

fn experience_widget(frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .borders(Borders::TOP)
        .border_type(BorderType::HeavyTripleDashed)
        .title_top(Line::raw(" Experience ").centered());
    let paragraph = Paragraph::new(EXPERIENCE)
        .block(block);
    frame.render_widget(paragraph, area);
}
