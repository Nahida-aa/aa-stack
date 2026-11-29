//! 提示横幅 —— 对应 Zed `ui::Banner`。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::{container, row, text};
use iced::{Element, Length};

pub struct Banner<Message> {
    message: String,
    action: Option<(String, Message)>,
}

impl<Message: Clone> Banner<Message> {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            action: None,
        }
    }

    pub fn action(mut self, label: impl Into<String>, message: Message) -> Self {
        self.action = Some((label.into(), message));
        self
    }

    pub fn into_element<'a>(self, theme: &'a AppTheme) -> Element<'a, Message>
    where
        Message: 'a,
    {
        let colors = theme.colors();
        let mut row = row![text(self.message).size(13.).color(colors.text)]
            .spacing(8)
            .align_y(iced::Alignment::Center);
        if let Some((label, message)) = self.action {
            row = row.push(
                iced::widget::button(text(label).size(12.))
                    .on_press(message)
                    .padding([4, 8]),
            );
        }
        container(row)
            .width(Length::Fill)
            .padding([8, 12])
            .style(move |_| container::Style {
                background: Some(iced::Background::Color(colors.elevated_surface_background)),
                border: iced::Border {
                    color: colors.border_variant,
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..container::Style::default()
            })
            .into()
    }
}
