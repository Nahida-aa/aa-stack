//! 动态设置项的子字段容器 —— 对应 Zed `DynamicItem` 的 `sub_fields` 渲染
//! （`settings_ui.rs:1326-1348`）。
//!
//! 形状：整块 `mx_8`（32px）；每行 `p_4`（16px）、顶部一条 1px 虚线边框、
//! `element_background` 20% 底色；最后一行补底部虚线；若该动态项是分组
//! 最后一项，再留 `mb_8`（32px）。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::{column, container};
use iced::{Element, Length, Padding};

use crate::components::divider::Divider;

/// 动态设置项的子字段容器（Zed `DynamicItem` 的 `sub_fields`）。
pub struct SettingsSubSection<'a, Message> {
    rows: Vec<Element<'a, Message>>,
    last_in_section: bool,
}

impl<'a, Message: Clone + 'a> Default for SettingsSubSection<'a, Message> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, Message: Clone + 'a> SettingsSubSection<'a, Message> {
    /// 空容器；用 [`Self::row`] 追加子字段。
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
            last_in_section: false,
        }
    }

    /// 追加一个子字段（用 `SettingItem::sub_field()` 渲染的行）。
    pub fn row(mut self, row: impl Into<Element<'a, Message>>) -> Self {
        self.rows.push(row.into());
        self
    }

    /// 是否是分组最后一项（Zed `extra_bottom_padding` → 底部 `mb_8`）。
    pub fn last_in_section(mut self, last_in_section: bool) -> Self {
        self.last_in_section = last_in_section;
        self
    }

    /// 渲染成元素，`theme` 用于取边框/底色令牌。
    pub fn into_element(self, theme: &'a AppTheme) -> Element<'a, Message> {
        let colors = theme.colors();
        let border = colors.border_variant;
        let background = iced::Color {
            a: 0.2,
            ..colors.element_background
        };

        let mut inner = column![].spacing(0).width(Length::Fill);
        for row in self.rows {
            inner = inner
                .push(Divider::horizontal_dashed().color(border).into_element(theme))
                .push(
                    container(row)
                        .width(Length::Fill)
                        .padding(16.0) // p_4
                        .style(move |_| container::Style {
                            background: Some(iced::Background::Color(background)),
                            ..container::Style::default()
                        }),
                );
        }
        // 最后一行的底部虚线（Zed 只在最后一个 sub_field 上加 border_b_1）。
        inner = inner.push(Divider::horizontal_dashed().color(border).into_element(theme));

        container(inner)
            .width(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: 32.0, // mx_8
                bottom: if self.last_in_section { 32.0 } else { 0.0 }, // mb_8
                left: 32.0,
            })
            .into()
    }
}
