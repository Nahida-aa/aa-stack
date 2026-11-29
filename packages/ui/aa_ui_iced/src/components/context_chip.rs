//! 上下文芯片 —— 对应 Zed agent 输入框里的 `@` mention 芯片。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::{container, row, text};
use iced::Element;

use crate::components::icon::{Icon, IconSize};

/// 一个 `@文件` / `@目录` 芯片，可带移除按钮。
pub struct ContextChip<Message> {
    label: String,
    on_remove: Option<Message>,
}

impl<Message: Clone> ContextChip<Message> {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            on_remove: None,
        }
    }

    pub fn on_remove(mut self, message: Message) -> Self {
        self.on_remove = Some(message);
        self
    }

    pub fn into_element<'a>(self, theme: &'a AppTheme) -> Element<'a, Message>
    where
        Message: 'a,
    {
        let colors = theme.colors();
        let mut content = row![
            Icon::new(aa_icons::IconName::AtSign)
                .size(IconSize::XSmall)
                .color(colors.text_muted)
                .into_element(theme),
            text(self.label).size(12.).color(colors.text),
        ]
        .spacing(4)
        .align_y(iced::Alignment::Center);
        if let Some(message) = self.on_remove {
            content = content.push(
                iced::widget::button(
                    Icon::new(aa_icons::IconName::GenericClose)
                        .size(IconSize::XSmall)
                        .color(colors.text_muted)
                        .into_element(theme),
                )
                .on_press(message)
                .padding(0)
                .style(move |_, _| iced::widget::button::Style {
                    background: None,
                    ..iced::widget::button::Style::default()
                }),
            );
        }
        container(content)
            .padding(iced::Padding {
                top: 3.0,
                right: 6.0,
                bottom: 3.0,
                left: 6.0,
            })
            .style(move |_| container::Style {
                background: Some(iced::Background::Color(colors.element_background)),
                border: iced::Border {
                    color: colors.border,
                    width: 1.0,
                    radius: 4.0.into(),
                },
                ..container::Style::default()
            })
            .into()
    }
}
