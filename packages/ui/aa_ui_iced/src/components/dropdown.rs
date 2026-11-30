//! 下拉按钮 —— 对应 Zed `ui::DropdownMenu` + `DropdownStyle::Outlined`。
//!
//! 这里只画触发器（带边框的中号按钮 + 尾部箭头）；菜单本体由宿主的
//! [`ContextMenu`](super::context_menu::ContextMenu) 提供并叠在窗口里，
//! 和 Zed `EnumVariantDropdown`（settings_ui/components/dropdown.rs）的组合一致。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::{button, row, text};
use iced::{Alignment, Element};

use crate::components::icon::{Icon, IconSize};

/// 一个 outlined 下拉触发器。
pub struct Dropdown<Message> {
    label: String,
    on_press: Option<Message>,
}

impl<Message: Clone> Dropdown<Message> {
    /// `label` 是当前选中项的文字；`on_press` 打开菜单。
    pub fn new(label: impl Into<String>, on_press: Message) -> Self {
        Self {
            label: label.into(),
            on_press: Some(on_press),
        }
    }

    pub fn into_element<'a>(self, theme: &'a AppTheme) -> Element<'a, Message>
    where
        Message: 'a,
    {
        let colors = theme.colors();
        // Zed ButtonLike：label 与尾图标之间是 DynamicSpacing::Base04（4px），
        // 按钮宽度随内容（不占满剩余空间）。
        let content = row![
            // Zed DropdownMenu trigger = ButtonSize::Medium，标签用默认 14px。
            text(self.label).size(14.).color(colors.text),
            // Zed 触发器图标：ChevronUpDown + XSmall + Muted。
            Icon::new(aa_icons::IconName::ChevronUpDown)
                .size(IconSize::XSmall)
                .color(colors.text_muted)
                .into_element(theme),
        ]
        .spacing(4)
        .align_y(Alignment::Center);

        button(content)
            .height(28.0) // Zed ButtonSize::Medium
            .padding(iced::Padding {
                top: 4.0,
                right: 10.0,
                bottom: 4.0,
                left: 10.0,
            })
            .on_press_maybe(self.on_press)
            .style(move |_, status| {
                // Zed ButtonStyle::Outlined 三态：
                // 常态 element_background + border_variant；
                // 悬停 ghost_element_hover + border（边框变亮）；
                // 按下 element_active + border_variant。
                let (background, border) = match status {
                    button::Status::Hovered => {
                        (colors.ghost_element_hover, colors.border)
                    }
                    button::Status::Pressed => {
                        (colors.element_active, colors.border_variant)
                    }
                    _ => (colors.element_background, colors.border_variant),
                };
                button::Style {
                    background: Some(iced::Background::Color(background)),
                    text_color: colors.text,
                    border: iced::Border {
                        color: border,
                        width: 1.0,
                        radius: 4.0.into(),
                    },
                    ..button::Style::default()
                }
            })
            .into()
    }
}
