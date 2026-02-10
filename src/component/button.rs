use crate::action::EventResult;
use crate::component::util::center;
use crate::component::Component;
use ratatui::layout::Rect;
use ratatui::text::Text;
use ratatui::widgets::Block;
use ratatui::Frame;
use ratzilla::event::{MouseEvent, MouseEventKind};

pub type TextButton<'a> = Button<'a, TextButtonContent>;

pub trait ButtonContent {
    fn on_click(&mut self) {}
    fn render(&mut self, frame: &mut Frame, area: Rect);
}

impl<B: Component> ButtonContent for B {
    fn render(&mut self, frame: &mut Frame<'_>, area: Rect) {
        self.render(frame, area);
    }
}

#[derive(Debug, Clone)]
pub struct Button<'a, B: ButtonContent> {
    hovered: bool,
    position: (u32, u32),
    selected: bool,
    size: (u32, u32),
    selected_block: Block<'a>,
    default_block: Block<'a>,
    hovered_block: Block<'a>,
    pub content: B,
}

#[derive(Debug, Clone, Default)]
pub struct TextButtonContent {
    pub text: String,
}
impl ButtonContent for TextButtonContent {
    fn render(&mut self, frame: &mut Frame, area: Rect) {
        let text = Text::raw(&self.text);
        frame.render_widget(text, area);
    }
}
impl Default for Button<'_, TextButtonContent> {
    fn default() -> Self {
        Self::new(TextButtonContent::default())
    }
}
impl<'a> Button<'a, TextButtonContent> {
    pub fn new_with_text(text: String) -> Self {
        let comp = TextButtonContent { text };
        Self::new(comp)
    }
}

impl<'a, B: ButtonContent> Button<'a, B> {
    pub fn new(content: B) -> Self {
        Self {
            hovered: false,
            selected: false,
            position: (0, 0),
            size: (0, 0),
            default_block: Default::default(),
            hovered_block: Default::default(),
            selected_block: Default::default(),
            content,
        }
    }
    pub fn with_hovered_block(mut self, block: Block<'a>) -> Self {
        self.hovered_block = block;
        self
    }
    pub fn with_default_block(mut self, block: Block<'a>) -> Self {
        self.default_block = block;
        self
    }
    pub fn with_selected_block(mut self, block: Block<'a>) -> Self {
        self.selected_block = block;
        self
    }
    // pub fn with_content(mut self, content: B) -> Self {
    //     self.content = content;
    //     self
    // }
    pub fn select(&mut self) {
        self.selected = true;
    }
    pub fn unselect(&mut self) {
        self.selected = false;
    }
}

impl<B: ButtonContent> Button<'_, B> {
    fn update(&mut self, area: Rect) {
        self.update_position(area.x as u32, area.y as u32);
        self.update_size((area.width as u32, area.height as u32));
    }
    fn get_block(&'_ self) -> &Block<'_> {
        if self.selected {
            &self.selected_block
        } else if self.hovered {
            &self.hovered_block
        } else {
            &self.default_block
        }
    }
    pub fn update_position(&mut self, x: u32, y: u32) {
        self.position = (x, y);
    }
    pub fn update_size(&mut self, size: (u32, u32)) {
        self.size = size;
    }
    pub fn is_above(&self, x: u32, y: u32) -> bool {
        x > self.position.0 && x < self.position.0 + self.size.0 &&
            y > self.position.1 && y < self.position.1 + self.size.1
    }
}

impl<B> Component for Button<'_, B>
where
    B: ButtonContent,
{
    fn receive_mouse_event(&mut self, mouse_event: &MouseEvent) -> EventResult {
        match mouse_event.event {
            MouseEventKind::Moved => {
                self.hovered = self.is_above(mouse_event.x, mouse_event.y);
            }
            MouseEventKind::Pressed => {
                if self.hovered {
                    self.content.on_click();
                    return EventResult::Clicked;
                }
            }
            _ => {}
        };
        EventResult::Noop
    }

    fn render(&mut self, frame: &mut Frame, rect: Rect) {
        self.update(rect);
        let block = self.get_block();
        let area = block.inner(rect);
        let center = center(area);
        frame.render_widget(block, rect);
        self.content.render(frame, center);
    }
}