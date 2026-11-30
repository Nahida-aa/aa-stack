//! 设置页分组标题 —— 对应 Zed `SettingsSectionHeader`
//! （`crates/settings_ui/src/components/section_items.rs`）。
//!
//! 形状：muted 小字（可带图标）+ 下方 1px 横线（`DividerColor::BorderFaded`）。
//! iced 侧没有 faded 令牌，用 `border_variant` 代替。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::{column, row};
use iced::{Alignment, Element, Length};

use crate::components::divider::Divider;
use crate::components::icon::{Icon, IconSize};
use crate::components::label::{Label, LabelSize};

/// 设置页分组标题（标题下方带横线）。
pub struct SettingsSectionHeader {
    label: String,
    icon: Option<aa_icons::IconName>,
}

impl SettingsSectionHeader {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
        }
    }

    /// 标题左侧图标（Zed `SettingsSectionHeader::icon`）。
    pub fn icon(mut self, icon: aa_icons::IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn into_element<'a, Message: Clone + 'a>(
        self,
        theme: &'a AppTheme,
    ) -> Element<'a, Message> {
        let colors = theme.colors();
        let mut label_row = row![].spacing(6).align_y(Alignment::Center);
        if let Some(icon) = self.icon {
            label_row = label_row.push(
                Icon::new(icon)
                    .size(IconSize::Small)
                    .color(colors.text_muted)
                    .into_element(theme),
            );
        }
        label_row = label_row.push(
            // Zed SettingsSectionHeader 用 buffer_font（编辑器字体）。
            Label::new(self.label)
                .size(LabelSize::Small)
                .color(colors.text_muted)
                .buffer_font()
                .into_element(theme),
        );

        let divider = Divider::horizontal().faded().into_element(theme);

        column![label_row, divider]
            .spacing(6)
            .width(Length::Fill)
            // Zed `px_8` = 32px（不是 8px：gpui 的 spacing 单位是 4px）。
            .padding(iced::Padding {
                top: 0.0,
                right: 32.0,
                bottom: 0.0,
                left: 32.0,
            })
            .into()
    }
}
