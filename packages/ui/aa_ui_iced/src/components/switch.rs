//! 开关 —— 对应 Zed `ui::Switch`（iced 底层用 toggler）。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::toggler;
use iced::Element;

/// 同名自由函数：带切换消息的开关（等价于 `Switch::new(active).on_toggle(msg).into_element(theme)`）。
pub fn switch<'a, Message: Clone + 'a>(
    active: bool,
    on_toggle: Message,
    theme: &'a AppTheme,
) -> Element<'a, Message> {
    Switch::new(active).on_toggle(on_toggle).into_element(theme)
}

pub struct Switch<Message> {
    active: bool,
    on_toggle: Option<Message>,
}

impl<Message: Clone> Switch<Message> {
    pub fn new(active: bool) -> Self {
        Self {
            active,
            on_toggle: None,
        }
    }

    pub fn on_toggle(mut self, message: Message) -> Self {
        self.on_toggle = Some(message);
        self
    }

    pub fn into_element<'a>(self, theme: &'a AppTheme) -> Element<'a, Message>
    where
        Message: 'a,
    {
        let colors = theme.colors();
        toggler(self.active)
            .on_toggle_maybe(self.on_toggle.map(|message| move |_| message.clone()))
            .size(20.0)
            .style(move |_, status: toggler::Status| {
                let toggled = match status {
                    toggler::Status::Active { is_toggled }
                    | toggler::Status::Hovered { is_toggled }
                    | toggler::Status::Disabled { is_toggled } => is_toggled,
                };
                toggler::Style {
                    background: if toggled {
                        iced::Background::Color(colors.text_accent)
                    } else {
                        iced::Background::Color(colors.element_background)
                    },
                    background_border_width: 1.0,
                    background_border_color: colors.border,
                    foreground: if toggled {
                        iced::Background::Color(colors.background)
                    } else {
                        iced::Background::Color(colors.text)
                    },
                    foreground_border_width: 0.0,
                    foreground_border_color: iced::Color::TRANSPARENT,
                    text_color: None,
                    border_radius: None,
                    padding_ratio: 0.1,
                }
            })
            .into()
    }
}
