//! 图标按钮 —— 对应 Zed 的 `ui::IconButton`（默认 Wide 形态 + Subtle 样式）。
//!
//! 上游 `IconButton::new` 的默认形态是 **Wide**：ButtonLike 基座（高
//! `ButtonSize::Default` 22px、水平 padding 4px），图标按 `icon_size` 渲染
//! （应用菜单 ☰ 用的是 `IconSize::Small` 14px）；Square 是可选形态，按钮盒 =
//! 图标边长。Subtle 三态：常态透明、悬停 `ghost_element_hover`、按下
//! `ghost_element_active`，图标色恒为文本色（上游 `Color::Default`）。

use aa_icons::IconName;
use aa_theme_iced::Theme as AppTheme;
use iced::widget::{button, svg};
use iced::{Background, Border, Element, Length};

use super::button::{BUTTON_HEIGHT, BUTTON_PADDING_HORIZONTAL};
use super::icon::IconSize;

/// 图标按钮的形态 —— 与上游 `IconButtonShape` 同名。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconButtonShape {
    /// 默认：ButtonLike 基座（高 22px、水平 padding 4px），宽度随内容。
    #[default]
    Wide,
    /// 按钮盒 = 图标边长的正方形。
    Square,
}

/// 一个图标按钮。
pub struct IconButton<Message> {
    icon: IconName,
    size: IconSize,
    shape: IconButtonShape,
    on_press: Option<Message>,
}

impl<Message: Clone> IconButton<Message> {
    /// 新建一个图标按钮；`on_press` 为 `None` 时按钮可画但点不动。
    pub fn new(icon: IconName, on_press: impl Into<Option<Message>>) -> Self {
        Self {
            icon,
            size: IconSize::default(),
            shape: IconButtonShape::default(),
            on_press: on_press.into(),
        }
    }

    /// 指定图标尺寸。
    pub fn icon_size(mut self, size: IconSize) -> Self {
        self.size = size;
        self
    }

    /// 指定形态。
    pub fn shape(mut self, shape: IconButtonShape) -> Self {
        self.shape = shape;
        self
    }

    /// 渲染成元素；`theme` 用于取色。
    pub fn into_element<'a>(self, theme: &'a AppTheme) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let colors = theme.colors();
        let handle =
            svg::Handle::from_memory(self.icon.svg_bytes().expect("图标未随 aa_icons 内嵌"));
        let icon_px = self.size.pixels();

        let (height, padding) = match self.shape {
            IconButtonShape::Wide => (BUTTON_HEIGHT, [0.0f32, BUTTON_PADDING_HORIZONTAL]),
            IconButtonShape::Square => (icon_px, [0.0f32, 0.0]),
        };

        button(
            svg::Svg::new(handle)
                .width(Length::Fixed(icon_px))
                .height(Length::Fixed(icon_px))
                .style(move |_, _| svg::Style {
                    color: Some(colors.text),
                }),
        )
        .height(Length::Fixed(height))
        .padding(padding)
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
                // 上游 ButtonLike 默认不设 rounding —— 直角。
                border: Border::default(),
                ..button::Style::default()
            }
        })
        .into()
    }
}
