//! 复制按钮 —— 对应 Zed `ui::CopyButton`（通知头部的「Copy Message」）。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::{button, text};
use iced::Element;

use crate::components::icon::{Icon, IconSize};

pub struct CopyButton<Message> {
    on_copy: Message,
}

impl<Message: Clone> CopyButton<Message> {
    pub fn new(on_copy: Message) -> Self {
        Self { on_copy }
    }

    pub fn into_element<'a>(self, theme: &'a AppTheme) -> Element<'a, Message>
    where
        Message: 'a,
    {
        let colors = theme.colors();
        button(
            iced::widget::row![
                Icon::new(aa_icons::IconName::Copy)
                    .size(IconSize::Small)
                    .color(colors.text_muted)
                    .into_element(theme),
                text("Copy Message").size(12.).color(colors.text_muted),
            ]
            .spacing(4),
        )
        .on_press(self.on_copy)
        .padding(iced::Padding {
            top: 3.0,
            right: 6.0,
            bottom: 3.0,
            left: 6.0,
        })
        .style(move |_, _| button::Style {
            background: None,
            text_color: colors.text,
            border: iced::Border {
                color: colors.border_variant,
                width: 1.0,
                radius: 4.0.into(),
            },
            ..button::Style::default()
        })
        .into()
    }
}
