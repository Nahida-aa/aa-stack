//! 可滚动区域 —— 对应 Zed `ui::WithScrollbar` / `Scrollbars`（iced 用 scrollable）。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::scrollable::{Direction, Scrollbar};
use iced::{Element, Length};

pub struct Scrollable<'a, Message> {
    content: Element<'a, Message>,
    show_scrollbar: bool,
}

impl<'a, Message: Clone + 'a> Scrollable<'a, Message> {
    pub fn new(content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            content: content.into(),
            show_scrollbar: true,
        }
    }

    pub fn show_scrollbar(mut self, show: bool) -> Self {
        self.show_scrollbar = show;
        self
    }

    pub fn into_element(self, _theme: &'a AppTheme) -> Element<'a, Message> {
        let scrollbar = if self.show_scrollbar {
            Scrollbar::new().width(8.0)
        } else {
            Scrollbar::hidden()
        };
        iced::widget::Scrollable::with_direction(
            self.content,
            Direction::Vertical(scrollbar),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}
