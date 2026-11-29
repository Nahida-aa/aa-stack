//! 快捷键提示 —— 对应 Zed `ui::KeybindingHint`（导航底部那一条）。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::text;
use iced::Element;

pub struct KeybindingHint {
    label: String,
}

impl KeybindingHint {
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into() }
    }

    pub fn into_element<'a, Message: Clone + 'a>(
        self,
        theme: &'a AppTheme,
    ) -> Element<'a, Message> {
        let colors = theme.colors();
        let keys = self.label.clone();
        iced::widget::row![
            text(self.label).size(12.).color(colors.text_muted),
            keycaps(keys, theme),
        ]
        .spacing(6)
        .align_y(iced::Alignment::Center)
        .into()
    }
}


/// 把 "Ctrl+Enter" 这类字符串渲染成带边框的键帽。
pub fn keycaps<'a, Message: Clone + 'a>(
    keys: String,
    theme: &'a AppTheme,
) -> iced::Element<'a, Message> {
    let colors = theme.colors();
    let mut row = iced::widget::row![].spacing(3).align_y(iced::Alignment::Center);
    for key in keys.split('+').map(|s| s.trim().to_owned()) {
        row = row.push(
            iced::widget::container(text(key).size(11.).color(colors.text))
                .padding(iced::Padding {
                    top: 2.0,
                    right: 5.0,
                    bottom: 2.0,
                    left: 5.0,
                })
                .style(move |_| iced::widget::container::Style {
                    background: Some(iced::Background::Color(colors.element_background)),
                    border: iced::Border {
                        color: colors.border,
                        width: 1.0,
                        radius: 3.0.into(),
                    },
                    ..iced::widget::container::Style::default()
                }),
        );
    }
    row.into()
}
