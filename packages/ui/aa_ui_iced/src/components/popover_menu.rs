//! Popover 浮层 —— 对应 Zed `crates/ui/src/components/popover_menu.rs`。
//!
//! 与 [`ContextMenu`](super::context_menu::ContextMenu) 的区别：
//! - `ContextMenu` 是**静态条目列表**（文字 + 消息 + 快捷键 + 子菜单）
//! - `PopoverMenu` 装**任意 view**（搜索框、列表、复杂面板）——Zed 的 Add Project
//!   弹出的就是 `SidebarRecentProjects::popover()`，不是静态菜单。
//!
//! iced 没有 popover / 绝对定位，所以这里返回一层**覆盖物**，由宿主叠在
//! `Stack` 最上面：底下是「点空白关浮层」，上面是定位好的内容本体。
//!
//! # 定位
//!
//! 和 Zed 一样按「锚点 + 角」定位：调用方给**触发按钮的某个角**（窗口坐标），
//! 再用 [`anchor`](PopoverMenu::anchor) 指定**浮层的哪个角**贴到该点，
//! [`offset`](PopoverMenu::offset) 做微调，最后把浮层 snap 回窗口内（8px 边距）。
//!
//! Add Project 的实际落点（Zed `sidebar.rs:6986` + `popover_menu.rs:246/376`）：
//! `.anchor(BottomRight)`、无 `.attach()`（默认解析成触发器的 `TopRight`）、
//! `.offset(-2,-2)`（有 child_bounds 时翻倍成 -4/-4）；按钮在窗口顶部，垂直方向
//! 溢出后翻转 → 浮层 **TopRight** 落在按钮 **BottomRight** + `(-4,+4)`，
//! 即「挂在按钮下面、右边缘比按钮右边缘缩进 4px」。
//!
//! ```ignore
//! let popover = PopoverMenu::new(button_bottom_right)
//!     .anchor(PopoverAnchor::TopRight)
//!     .offset(Vector::new(-4., 4.))
//!     .content(search_box.into_element());
//! stack = stack.push(popover.overlay(&theme, viewport, Message::Dismiss));
//! ```

use aa_theme_iced::Theme as AppTheme;
use iced::widget::{container, mouse_area};
use iced::{
    Alignment, Background, Border, Color, Element, Fill, Length, Padding, Point, Shadow, Size,
    Vector,
};

/// 浮层 snap 回窗口内时的边距（Zed `snap_to_window_with_margin(px(8.))`）。
const VIEWPORT_MARGIN: f32 = 8.;
/// 浮层圆角（zed `Radius::Medium`）。
const POPOVER_RADIUS: f32 = 6.;
/// 浮层内边距。
const POPOVER_PADDING: f32 = 4.;

/// 浮层的哪个角贴到锚点（对应 gpui `Anchor`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PopoverAnchor {
    TopLeft,
    /// 默认：Zed 的 popover 多数挂在触发器右下、右对齐。
    #[default]
    TopRight,
    BottomLeft,
    BottomRight,
}

/// 一个 popover：锚点 + 角 + 任意内容。
pub struct PopoverMenu<'a, Message> {
    /// 锚点：触发按钮的某个角（窗口坐标）。
    anchor_point: Point,
    anchor: PopoverAnchor,
    offset: Vector,
    content: Option<Element<'a, Message>>,
    min_width: Option<f32>,
}

impl<'a, Message> PopoverMenu<'a, Message> {
    /// 以锚点（触发按钮的角，窗口坐标）创建 popover。
    pub fn new(anchor_point: Point) -> Self {
        Self {
            anchor_point,
            anchor: PopoverAnchor::default(),
            offset: Vector::default(),
            content: None,
            min_width: None,
        }
    }

    /// 浮层的哪个角贴到锚点。
    pub fn anchor(mut self, anchor: PopoverAnchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// 相对锚点的像素微调（Zed `PopoverMenu::offset`，注意它在有 child_bounds
    /// 时会翻倍——调用方要传翻倍后的值，见模块文档）。
    pub fn offset(mut self, offset: Vector) -> Self {
        self.offset = offset;
        self
    }

    /// 设置浮层内容（任意 Element）。
    pub fn content(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// 浮层最小宽度（默认不限制，由内容决定）。
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = Some(width);
        self
    }
}

impl<'a, Message: Clone + 'a> PopoverMenu<'a, Message> {
    /// 排成覆盖物；`on_dismiss` 是「点了浮层外面」时产出的消息。
    ///
    /// `viewport` 用来把浮层 snap 回窗口内（左边/顶边至少留 `VIEWPORT_MARGIN`）。
    pub fn overlay(
        self,
        theme: &'a AppTheme,
        viewport: Size,
        on_dismiss: Message,
    ) -> Element<'a, Message> {
        let colors = theme.colors();
        let body = container(self.content.expect("PopoverMenu 必须有 content"))
            .padding(POPOVER_PADDING)
            .width(self.min_width.map(Length::Fixed).unwrap_or(Length::Shrink))
            .style(move |_| container::Style {
                background: Some(Background::Color(colors.elevated_surface_background)),
                border: Border {
                    color: colors.border_variant,
                    width: 1.0,
                    radius: POPOVER_RADIUS.into(),
                },
                shadow: Shadow {
                    offset: Vector::new(0., 4.),
                    blur_radius: 16.,
                    color: Color::from_rgba(0., 0., 0., 0.35),
                },
                ..container::Style::default()
            });

        // 锚点 + offset，再 snap 回窗口内（Zed snap_to_window_with_margin(8)）。
        let x = (self.anchor_point.x + self.offset.x)
            .clamp(VIEWPORT_MARGIN, (viewport.width - VIEWPORT_MARGIN).max(VIEWPORT_MARGIN));
        let y = (self.anchor_point.y + self.offset.y)
            .clamp(VIEWPORT_MARGIN, (viewport.height - VIEWPORT_MARGIN).max(VIEWPORT_MARGIN));

        // 用「对齐 + 单侧 padding」把浮层的目标角放到 (x, y)，
        // 不需要预先知道浮层尺寸（iced 没有 absolute 定位）。
        // 注意只设一侧 padding：另一侧留给 VIEWPORT_MARGIN，否则内宽会被吃光。
        let (align_x, align_y, padding) = match self.anchor {
            PopoverAnchor::TopLeft => (
                Alignment::Start,
                Alignment::Start,
                Padding {
                    top: y,
                    left: x,
                    right: VIEWPORT_MARGIN,
                    bottom: VIEWPORT_MARGIN,
                },
            ),
            PopoverAnchor::TopRight => (
                Alignment::End,
                Alignment::Start,
                Padding {
                    top: y,
                    // align End 时右 padding = 窗口宽 - x，使浮层右边缘落在 x。
                    right: viewport.width - x,
                    left: VIEWPORT_MARGIN,
                    bottom: VIEWPORT_MARGIN,
                },
            ),
            PopoverAnchor::BottomLeft => (
                Alignment::Start,
                Alignment::End,
                Padding {
                    top: VIEWPORT_MARGIN,
                    left: x,
                    right: VIEWPORT_MARGIN,
                    bottom: viewport.height - y,
                },
            ),
            PopoverAnchor::BottomRight => (
                Alignment::End,
                Alignment::End,
                Padding {
                    top: VIEWPORT_MARGIN,
                    right: viewport.width - x,
                    left: VIEWPORT_MARGIN,
                    bottom: viewport.height - y,
                },
            ),
        };

        let positioned = container(mouse_area(body).interaction(iced::mouse::Interaction::Idle))
            .width(Fill)
            .height(Fill)
            .align_x(align_x)
            .align_y(align_y)
            .padding(padding);

        // 底下「点空白关浮层」层。
        let dismiss = mouse_area(
            container(iced::widget::Space::new())
                .width(Fill)
                .height(Fill),
        )
        .on_press(on_dismiss);

        iced::widget::stack![
            container(iced::widget::Space::new())
                .width(Fill)
                .height(Fill),
            dismiss,
            positioned
        ]
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_sets_anchor_offset_and_min_width() {
        let menu: PopoverMenu<'_, ()> = PopoverMenu::new(Point::new(120.0, 40.0))
            .anchor(PopoverAnchor::TopRight)
            .offset(Vector::new(-4.0, 4.0))
            .min_width(240.0);
        assert_eq!(menu.anchor_point, Point::new(120.0, 40.0));
        assert_eq!(menu.anchor, PopoverAnchor::TopRight);
        assert_eq!(menu.offset, Vector::new(-4.0, 4.0));
        assert_eq!(menu.min_width, Some(240.0));
        assert!(menu.content.is_none());
    }

    #[test]
    fn default_anchor_is_top_right() {
        let menu: PopoverMenu<'_, ()> = PopoverMenu::new(Point::new(120.0, 40.0));
        assert_eq!(menu.anchor, PopoverAnchor::TopRight);
    }
}
