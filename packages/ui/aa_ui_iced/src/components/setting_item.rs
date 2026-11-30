//! 设置项行 —— 对应 Zed `render_settings_item_layout`（`settings_ui.rs:1413`）：
//! 左侧标题 + 描述（muted 小字），右侧控件，`justify_between`。
//!
//! 纵向尺寸照搬 Zed 的 `SettingsPageItem::render`：外层 `px_8`（32px），
//! 内容 `pt_4`（16px）+ `pb_4`（16px），分组最后一项换成 `pb_10`（40px）；
//! 非最后一项在 `px_8` 内补一条 1px 分隔线。

use aa_icons::IconName;
use aa_theme_iced::Theme as AppTheme;
use iced::Element;
use iced::{Length, Padding};

use crate::components::divider::Divider;
use crate::components::icon::{Icon, IconSize};
use crate::components::label::{Label, LabelSize};

pub struct SettingItem<'a, Message> {
    title: String,
    description: String,
    control: Element<'a, Message>,
    /// 标题左侧图标（Zed 设置项本身没有，用于环境等带类型的行）。
    icon: Option<IconName>,
    /// 是否是所属分组的最后一项（Zed `extra_bottom_padding`）。
    last_in_section: bool,
    /// 项下是否画分隔线（Zed `bottom_border`）。
    divider: bool,
    /// 是否是 DynamicItem 的子字段：不加 px_8 与上下 padding，
    /// 由外层 `SettingsSubSection` 的 `p_4` 提供留白。
    sub_field: bool,
    /// 覆盖底部内边距（Zed 有子字段的判别项是 `pb_4` + `pb_4`）。
    bottom_padding: Option<f32>,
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
            icon: None,
            // 默认按「单独一项」处理：pb_10 且没有分隔线。
            last_in_section: true,
            divider: false,
            sub_field: false,
            bottom_padding: None,
        }
    }

    /// 是否是分组最后一项（true = `pb_10`，false = `pb_4`）。
    pub fn last_in_section(mut self, last_in_section: bool) -> Self {
        self.last_in_section = last_in_section;
        self
    }

    /// 项下是否画 1px 分隔线（分组内非最后一项为 true）。
    pub fn divider(mut self, divider: bool) -> Self {
        self.divider = divider;
        self
    }

    /// 作为 DynamicItem 的子字段渲染（Zed `sub_field = true`）。
    pub fn sub_field(mut self) -> Self {
        self.sub_field = true;
        self
    }

    /// 标题左侧图标（尺寸 XSmall、muted 色）。
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// 覆盖底部内边距（Zed `DynamicItem` 判别项在有子字段时再补 `pb_4`）。
    pub fn bottom_padding(mut self, bottom: f32) -> Self {
        self.bottom_padding = Some(bottom);
        self
    }

    pub fn into_element(self, theme: &'a AppTheme) -> Element<'a, Message> {
        let colors = theme.colors();
        // Zed 左列 `w_full max_w_2_3`；iced 没有百分比 max-width，
        // 用 Fill 让右侧控件保持自然宽度、左列吃掉剩余空间。
        let mut title_row = iced::widget::row![]
            .spacing(4) // Zed 标题行 gap_1
            .align_y(iced::Alignment::Center);
        if let Some(icon) = self.icon {
            title_row = title_row.push(
                Icon::new(icon)
                    .size(IconSize::XSmall)
                    .color(colors.text_muted)
                    .into_element(theme),
            );
        }
        title_row = title_row.push(
            // Zed render_settings_item_layout：标题用默认 LabelSize（14px）。
            Label::new(self.title).size(LabelSize::Medium).into_element(theme),
        );

        let left = iced::widget::column![
            title_row,
            Label::new(self.description)
                .size(LabelSize::Small)
                .color(colors.text_muted)
                .into_element(theme),
        ]
        .spacing(4) // Zed 标题行与描述之间 gap_1
        .width(Length::Fill);

        let row = iced::widget::row![left, self.control]
            .width(Length::Fill)
            .spacing(16)
            .align_y(iced::Alignment::Center)
            .padding(Padding {
                top: if self.sub_field { 0.0 } else { 16.0 }, // pt_4
                right: 0.0,
                bottom: if self.sub_field {
                    0.0
                } else {
                    self.bottom_padding
                        .unwrap_or(if self.last_in_section { 40.0 } else { 16.0 }) // pb_10 / pb_4
                },
                left: 0.0,
            });

        if self.sub_field {
            // 子字段：留白由 SettingsSubSection 的 p_4 统一提供。
            return row.into();
        }

        let mut content = iced::widget::column![row].spacing(0).width(Length::Fill);
        if self.divider {
            content = content.push(Divider::horizontal().faded().into_element(theme));
        }

        // 外层 px_8：内容与分隔线共用 32px 的左右留白。
        iced::widget::container(content)
            .width(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: 32.0,
                bottom: 0.0,
                left: 32.0,
            })
            .into()
    }
}
