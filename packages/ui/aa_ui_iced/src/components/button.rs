//! 文字按钮 —— 对应 Zed 的 `ui::Button`（ButtonLike 基座 + 默认 Subtle 样式）。
//!
//! ButtonLike 基座的几何常量照搬（`button_like.rs`）：高度
//! `ButtonSize::Default`（22px）、水平 padding `DynamicSpacing::Base04`（4px）、
//! icon 与 label 之间 gap 4px；**圆角默认没有**（上游 `self.rounding` 默认
//! `None`，不显式设置就是直角）。Subtle 三态：常态 `ghost_element_background`
//! （透明）、悬停 `ghost_element_hover`、按下 `ghost_element_active`，label 与
//! 图标色恒为文本色（上游 `Color::Default`）。

use aa_icons::IconName;
use aa_theme_iced::Theme as AppTheme;
use iced::widget::{button, image, row, text};
use iced::{Alignment, Background, Border, Element, Length};

use super::icon::{IconSize, image_handle};
use super::label::LabelSize;

/// 按钮的高度 —— 上游 `ButtonSize::Default`（`rems_from_px(22.)`）。
pub const BUTTON_HEIGHT: f32 = 22.0;

/// 按钮的水平内边距 —— 上游 `DynamicSpacing::Base04`（4px）。
pub const BUTTON_PADDING_HORIZONTAL: f32 = 4.0;

/// icon 与 label 之间的间距 —— 上游 `DynamicSpacing::Base04`（4px）。
pub const BUTTON_CONTENT_GAP: f32 = 4.0;

/// 按钮的圆角 —— 上游 `ButtonLike::new` 默认 `rounding = Some(ALL)`，四角
/// `rounded_sm` = `rems(0.25)` = 4px。
pub const BUTTON_ROUNDING: f32 = 4.0;

/// 一个文字按钮（可带首/尾图标）。
pub struct Button<Message> {
    label: String,
    label_size: LabelSize,
    /// (图标, 是否静音色)。静音 = `text_muted` 令牌（上游分支按钮的
    /// `Color::Muted`）。
    start_icon: Option<(IconName, bool)>,
    end_icon: Option<IconName>,
    on_press: Option<Message>,
    /// 双击按钮时产生的消息（例如标题栏标题双击进入编辑）。
    /// 用内容上的 `mouse_area` 实现：必须在 button 内部，否则 button 的
    /// `on_press` 捕获鼠标事件后外层 `mouse_area` 收不到双击。
    on_double_click: Option<Message>,
    /// 对应 Zed `Button::full_width()`。
    full_width: bool,
}

impl<Message: Clone> Button<Message> {
    /// 新建一个文字按钮；`on_press` 为 `None` 时按钮可画但点不动。
    pub fn new(label: impl Into<String>, on_press: impl Into<Option<Message>>) -> Self {
        Self {
            label: label.into(),
            label_size: LabelSize::default(),
            start_icon: None,
            end_icon: None,
            on_press: on_press.into(),
            on_double_click: None,
            full_width: false,
        }
    }

    /// 文字尺寸。
    pub fn label_size(mut self, size: LabelSize) -> Self {
        self.label_size = size;
        self
    }

    /// 首部图标（文本色）。图标按 [`IconSize::XSmall`] 渲染（上游标题栏的
    /// 分支/项目按钮都是 XSmall）。
    pub fn start_icon(mut self, icon: IconName) -> Self {
        self.start_icon = Some((icon, false));
        self
    }

    /// 首部图标，静音色（上游分支按钮的 `Color::Muted`）。
    pub fn start_icon_muted(mut self, icon: IconName) -> Self {
        self.start_icon = Some((icon, true));
        self
    }

    /// 尾部图标 —— 下拉触发器的小箭头（上游项目名按钮的
    /// `IconName::ChevronDown` + `IconSize::XSmall`）。
    pub fn end_icon(mut self, icon: IconName) -> Self {
        self.end_icon = Some(icon);
        self
    }

    /// 双击按钮时产生的消息。单击仍走 `on_press`。
    pub fn on_double_click(mut self, message: Message) -> Self {
        self.on_double_click = Some(message);
        self
    }

    /// 撑满父容器宽度（Zed `Button::full_width()`）。
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// 渲染成元素；`theme` 用于取色。
    pub fn into_element<'a>(self, theme: &'a AppTheme) -> Element<'a, Message>
    where
        Message: 'a,
    {
        let colors = theme.colors();
        let icon_svg = |icon: IconName, muted: bool| {
            let color = if muted {
                colors.text_muted
            } else {
                colors.text
            };
            image::Image::new(image_handle(icon, IconSize::XSmall, color))
                .width(Length::Fixed(IconSize::XSmall.pixels()))
                .height(Length::Fixed(IconSize::XSmall.pixels()))
        };

        // 内容行撑满按钮内高：iced 的 Button 布局是纯 padded（子元素贴左上角，
        // 不居中），不像 gpui 的 h_flex 默认 items_center —— 必须自己撑高居中。
        let mut content = row![]
            .height(Length::Fill)
            .spacing(BUTTON_CONTENT_GAP)
            .align_y(Alignment::Center);
        if let Some((icon, muted)) = self.start_icon {
            content = content.push(icon_svg(icon, muted));
        }
        content = content.push(text(self.label).size(self.label_size.pixels()));
        if let Some(icon) = self.end_icon {
            content = content.push(icon_svg(icon, false));
        }

        // Zed ButtonLike.full_width() 同时打开 justify_center + text_center：
        // 按钮撑满后标签必须水平居中，不能留在左边缘。
        let content: iced::Element<'_, Message> = if self.full_width {
            iced::widget::container(content)
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .into()
        } else {
            content.into()
        };
        // 双击必须挂在 button 内容上：button 有 on_press 时会捕获鼠标事件，
        // 包在 button 外层的 mouse_area 收不到双击。
        let content = match self.on_double_click {
            Some(message) => iced::widget::mouse_area(content)
                .on_double_click(message)
                .into(),
            None => content,
        };
        let mut button = button(content);
        if self.full_width {
            button = button.width(Length::Fill);
        }
        button
            .height(Length::Fixed(BUTTON_HEIGHT))
            .padding([0.0, BUTTON_PADDING_HORIZONTAL])
            .on_press_maybe(self.on_press)
            .style(move |_, status| {
                let background = match status {
                    button::Status::Hovered => Some(colors.ghost_element_hover),
                    button::Status::Pressed => Some(colors.ghost_element_active),
                    _ => None,
                };
                button::Style {
                    background: background.map(Background::Color),
                    text_color: colors.text,
                    // 上游 ButtonLike::new 默认 rounding = Some(ALL)，即
                    // 四角 rounded_sm（4px）。
                    border: Border {
                        radius: BUTTON_ROUNDING.into(),
                        ..Border::default()
                    },
                    ..button::Style::default()
                }
            })
            .into()
    }
}
