//! 设置项行 —— 对应 Zed `render_settings_item_layout`（`settings_ui.rs:1413`）：
//! 左侧标题 + 描述（muted 小字），右侧控件，`justify_between`。

use aa_theme_iced::Theme as AppTheme;
use iced::{Element, Length};

use crate::components::label::{Label, LabelSize};

pub struct SettingItem<'a, Message> {
    title: String,
    description: String,
    control: Element<'a, Message>,
}

impl<'a, Message: Clone + 'a> SettingItem<'a, Message> {
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        control: Element<'a, Message>,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            control,
        }
    }

    pub fn into_element(self, theme: &'a AppTheme) -> Element<'a, Message> {
        let colors = theme.colors();
        let left = iced::widget::column![
            // Zed render_settings_item_layout：标题用默认 LabelSize（14px）。
            Label::new(self.title).size(LabelSize::Medium).into_element(theme),
            Label::new(self.description)
                .size(LabelSize::Small)
                .color(colors.text_muted)
                .into_element(theme),
        ]
        .spacing(4)
        .width(Length::Fill);

        iced::widget::row![left, self.control]
            .spacing(16)
            .align_y(iced::Alignment::Center)
            .padding(iced::Padding {
                top: 0.0,
                right: 8.0,
                bottom: 0.0,
                left: 8.0,
            })
            .into()
    }
}
