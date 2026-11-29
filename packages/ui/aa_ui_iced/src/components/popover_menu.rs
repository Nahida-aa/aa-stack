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
//! ```ignore
//! let popover = PopoverMenu::new(position)
//!     .content(search_box.into_element());
//! stack = stack.push(popover.overlay(&theme, Message::Dismiss));
//! ```

use aa_theme_iced::Theme as AppTheme;
use iced::widget::{container, mouse_area};
use iced::{
    Alignment, Background, Border, Color, Element, Fill, Length, Padding, Point, Shadow, Vector,
};

/// 浮层到窗口边缘的留白（与 ContextMenu 同值）。
const VIEWPORT_MARGIN: f32 = 8.;
/// 浮层圆角（zed `Radius::Medium`）。
const POPOVER_RADIUS: f32 = 6.;
/// 浮层内边距。
const POPOVER_PADDING: f32 = 4.;

/// 一个 popover：位置 + 任意内容。
pub struct PopoverMenu<'a, Message> {
    position: Point,
    content: Option<Element<'a, Message>>,
    min_width: Option<f32>,
}

impl<'a, Message> PopoverMenu<'a, Message> {
    /// 以窗口坐标创建 popover。
    pub fn new(position: Point) -> Self {
        Self {
            position,
            content: None,
            min_width: None,
        }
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
    pub fn overlay(
        self,
        theme: &'a AppTheme,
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

        // 定位：外层 Fill + 左上内边距；留出边距避免贴窗口边缘。
        let position = self.position;
        let positioned = container(mouse_area(body).interaction(iced::mouse::Interaction::Idle))
            .width(Fill)
            .height(Fill)
            .align_x(Alignment::Start)
            .align_y(Alignment::Start)
            .padding(Padding {
                top: (position.y - VIEWPORT_MARGIN).max(0.),
                left: (position.x - VIEWPORT_MARGIN).max(0.),
                right: VIEWPORT_MARGIN,
                bottom: VIEWPORT_MARGIN,
            });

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
    fn builder_sets_position_and_min_width() {
        let menu: PopoverMenu<'_, ()> = PopoverMenu::new(Point::new(120.0, 40.0)).min_width(240.0);
        assert_eq!(menu.position, Point::new(120.0, 40.0));
        assert_eq!(menu.min_width, Some(240.0));
        assert!(menu.content.is_none());
    }
}
