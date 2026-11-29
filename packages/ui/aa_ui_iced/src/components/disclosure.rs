//! 折叠三角 —— 对应 Zed `ui::Disclosure` / `aa_ui_zed::components::Disclosure`。
//!
//! Zed 侧栏的手写版本是 ChevronDown/ChevronRight + `Color::Muted` + `IconSize::Small`，
//! 图标色走 `icon_muted` 语义令牌。iced 没有可继承的 theme context，主题显式传入。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::button;
use iced::Element;

use super::icon::{Icon, IconSize};

/// 可点击的折叠三角。
pub struct Disclosure<'a, Message> {
    theme: &'a AppTheme,
    is_open: bool,
    on_toggle: Option<Box<dyn Fn() -> Message + 'a>>,
}

impl<'a, Message: Clone + 'a> Disclosure<'a, Message> {
    /// 新建：传主题与当前展开态。
    pub fn new(theme: &'a AppTheme, is_open: bool) -> Self {
        Self { theme, is_open, on_toggle: None }
    }

    /// 点击时发出的消息。
    pub fn on_toggle(mut self, handler: impl Fn() -> Message + 'a) -> Self {
        self.on_toggle = Some(Box::new(handler));
        self
    }

    /// 排出元素。
    pub fn into_element(self) -> Element<'a, Message> {
        let colors = self.theme.colors();
        let icon = Icon::new(if self.is_open {
            aa_icons::IconName::ChevronDown
        } else {
            aa_icons::IconName::ChevronRight
        })
        .size(IconSize::Small)
        .color(colors.icon_muted)
        .into_element(self.theme);

        match self.on_toggle {
            Some(handler) => button(icon)
                .padding(0)
                .on_press(handler())
                .style(move |_, status| button::Style {
                    background: match status {
                        button::Status::Hovered => Some(colors.ghost_element_hover.into()),
                        button::Status::Pressed => Some(colors.ghost_element_active.into()),
                        _ => None,
                    },
                    ..button::Style::default()
                })
                .into(),
            None => icon,
        }
    }
}
