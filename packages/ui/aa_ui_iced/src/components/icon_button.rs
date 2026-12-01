//! 图标按钮 —— 对应 Zed 的 `ui::IconButton`（默认 Wide 形态 + Subtle 样式）。
//!
//! 上游 `IconButton::new` 的默认形态是 **Wide**：ButtonLike 基座（高
//! `ButtonSize::Default` 22px、水平 padding 4px），图标按 `icon_size` 渲染
//! （应用菜单 ☰ 用的是 `IconSize::Small` 14px）；Square 是可选形态，按钮盒 =
//! 图标边长。Subtle 三态：常态透明、悬停 `ghost_element_hover`、按下
//! `ghost_element_active`，图标色恒为文本色（上游 `Color::Default`）。

use aa_icons::IconName;
use aa_theme_iced::Theme as AppTheme;
use iced::widget::{button, container, image};
use iced::{Alignment, Background, Border, Element, Length};

use super::button::{BUTTON_HEIGHT, BUTTON_PADDING_HORIZONTAL, BUTTON_ROUNDING};
use super::icon::{image_handle, IconSize};

/// 图标按钮的悬停底色风格。
///
/// `Subtle` 是默认（ghost 令牌，侧栏切换按钮那种）；Zed 项目头的 `+` / `···`
/// 用 `Element`：hover `element_background`、按下 `element_active`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconButtonStyle {
    /// 半透明 ghost 底色（默认）。
    #[default]
    Subtle,
    /// 有实体感的 element 底色（Zed 项目头按钮）。
    Element,
    /// 填充强调色（Zed ButtonStyle::Filled，发送按钮用）。
    Filled,
}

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
    icon_color: Option<iced::Color>,
    /// toggle 选中时的图标色（Zed selected_icon_color）。
    selected_icon_color: Option<iced::Color>,
    toggled: bool,
    size: IconSize,
    shape: IconButtonShape,
    style: IconButtonStyle,
    on_press: Option<Message>,
}

impl<Message: Clone> IconButton<Message> {
    /// 新建一个图标按钮；`on_press` 为 `None` 时按钮可画但点不动。
    pub fn new(icon: IconName, on_press: impl Into<Option<Message>>) -> Self {
        Self {
            icon,
            icon_color: None,
            selected_icon_color: None,
            toggled: false,
            size: IconSize::default(),
            shape: IconButtonShape::default(),
            style: IconButtonStyle::default(),
            on_press: on_press.into(),
        }
    }

    /// 指定图标尺寸。
    /// 图标染色（未设置时用主题 text 色）。
    pub fn icon_color(mut self, color: iced::Color) -> Self {
        self.icon_color = Some(color);
        self
    }

    /// toggle 开启时的图标色。
    pub fn selected_icon_color(mut self, color: iced::Color) -> Self {
        self.selected_icon_color = Some(color);
        self
    }

    /// 切换态（对应 Zed IconButton::toggle_state）。
    pub fn toggle_state(mut self, toggled: bool) -> Self {
        self.toggled = toggled;
        self
    }

    pub fn icon_size(mut self, size: IconSize) -> Self {
        self.size = size;
        self
    }

    /// 指定悬停底色风格。
    pub fn style(mut self, style: IconButtonStyle) -> Self {
        self.style = style;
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
        let icon_color = if self.toggled {
            self.selected_icon_color
                .or(self.icon_color)
                .unwrap_or(colors.text)
        } else {
            self.icon_color.unwrap_or(colors.text)
        };
        let handle = image_handle(self.icon, self.size, icon_color);
        let icon_px = self.size.pixels();

        let (height, padding) = match self.shape {
            IconButtonShape::Wide => (BUTTON_HEIGHT, [0.0f32, BUTTON_PADDING_HORIZONTAL]),
            IconButtonShape::Square => (icon_px, [0.0f32, 0.0]),
        };

        // iced 的 Button 不居中子元素（纯 padded 布局）——图标包一层撑满内高
        // 的容器做垂直居中（上游 ButtonLike 的 h_flex 默认 items_center）。
        let icon = container(
            image::Image::new(handle)
                .width(Length::Fixed(icon_px))
                .height(Length::Fixed(icon_px)),
        )
        // 宽度保持 Shrink（Fill 会把 Shrink 宽度的按钮撑满整行）；
        // 高度撑满以获得垂直居中的参照。
        .height(Length::Fill)
        .align_y(Alignment::Center);

        button(icon)
            .height(Length::Fixed(height))
            .padding(padding)
            .on_press_maybe(self.on_press)
            .style(move |_, status| {
                let background = match (self.style, status) {
                    // Zed ButtonStyle::Filled = element_background（不是 accent）。
                    (IconButtonStyle::Filled, _) => {
                        Some(iced::Background::Color(colors.element_background))
                    }
                    // 选中态只改前景色（图标色 selected_icon_color），不改背景：
                    // Zed IconButton::render 在 is_selected 时只设置 icon_color。
                    (IconButtonStyle::Element, button::Status::Hovered) => {
                        Some(iced::Background::Color(colors.element_background))
                    }
                    (IconButtonStyle::Element, button::Status::Pressed) => {
                        Some(iced::Background::Color(colors.element_active))
                    }
                    (_, button::Status::Hovered) => {
                        Some(iced::Background::Color(colors.ghost_element_hover))
                    }
                    (_, button::Status::Pressed) => {
                        Some(iced::Background::Color(colors.ghost_element_active))
                    }
                    _ => None,
                };
                button::Style {
                    background,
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
