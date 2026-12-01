//! 跟随鼠标、出现在光标右下方的浮层提示 —— Zed `gpui` tooltip 的 iced 实现。
//!
//! iced 内置 `tooltip::Position::FollowCursor` 把气泡放在光标**上方**
//! （`y = cursor.y - height`）；Zed 是 `cursor + (1,1)`，越界翻到左/上
//! （zed `window.rs:4251`）。本组件照搬 iced 0.14 `widget::tooltip` 的
//! Widget 结构（见 `~/.cargo/registry/src/*/iced_widget-0.14.2/src/tooltip.rs`），
//! 只替换 `Overlay::layout` 里的定位计算。
//!
//! 状态机（Idle/Hovered/Open+cursor）放在 `tree.state`，属技术态，不进 App 业务状态。

use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{self, Widget};
use iced::advanced::{Clipboard, Shell};
use iced::time::{Duration, Instant};
use iced::window;
use iced::{Element, Event, Length, Padding, Point, Rectangle, Size, Vector};

/// 气泡与光标的偏移（Zed `point(px(1.), px(1.))`）。
const CURSOR_OFFSET: f32 = 1.0;
/// 气泡与视口边缘的最小留白。
const VIEWPORT_MARGIN: f32 = 2.0;

/// 跟随光标、在右下方展开的 tooltip。
pub struct CursorTooltip<'a, Message> {
    content: Element<'a, Message>,
    tooltip: Element<'a, Message>,
    gap: f32,
    padding: f32,
    delay: Duration,
}

impl<'a, Message> CursorTooltip<'a, Message>
where
    Message: Clone,
{
    pub fn new(
        content: impl Into<Element<'a, Message>>,
        tooltip: impl Into<Element<'a, Message>>,
    ) -> Self {
        Self {
            content: content.into(),
            tooltip: tooltip.into(),
            gap: 6.0,
            padding: 5.0,
            delay: Duration::from_millis(500),
        }
    }
}

impl<Message> Widget<Message, iced::Theme, iced::Renderer> for CursorTooltip<'_, Message>
where
    Message: Clone,
{
    fn children(&self) -> Vec<widget::Tree> {
        vec![
            widget::Tree::new(&self.content),
            widget::Tree::new(&self.tooltip),
        ]
    }

    fn diff(&self, tree: &mut widget::Tree) {
        tree.diff_children(&[self.content.as_widget(), self.tooltip.as_widget()]);
    }

    fn tag(&self) -> widget::tree::Tag {
        widget::tree::Tag::of::<State>()
    }

    fn state(&self) -> widget::tree::State {
        widget::tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut widget::Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn update(
        &mut self,
        tree: &mut widget::Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Event::Mouse(_) | Event::Window(window::Event::RedrawRequested(_)) = event {
            let state = tree.state.downcast_mut::<State>();
            let now = Instant::now();
            let cursor_position = cursor.position_over(layout.bounds());

            // 与 iced 0.14 内置 tooltip 的状态机逐分支一致：时间判断必须
            // 放在 (Hovered, Some) => Open 之前，且 Open 时要 invalidate_layout，
            // 否则延迟到期后的第一次 RedrawRequested 只留下 Hovered 状态，
            // 气泡要等下一次鼠标移动才画出来。
            match (*state, cursor_position) {
                (State::Idle, Some(cursor_position)) => {
                    if self.delay == Duration::ZERO {
                        *state = State::Open { cursor_position };
                        shell.invalidate_layout();
                    } else {
                        *state = State::Hovered { at: now };
                    }
                    shell.request_redraw_at(now + self.delay);
                }
                (State::Hovered { .. }, None) => {
                    *state = State::Idle;
                }
                (State::Hovered { at, .. }, _) if at.elapsed() < self.delay => {
                    shell.request_redraw_at(now + self.delay - at.elapsed());
                }
                (State::Hovered { .. }, Some(cursor_position)) => {
                    *state = State::Open { cursor_position };
                    shell.invalidate_layout();
                }
                (
                    State::Open {
                        cursor_position: last,
                    },
                    Some(cursor_position),
                ) if last != cursor_position => {
                    *state = State::Open { cursor_position };
                    shell.request_redraw();
                }
                (State::Open { .. }, None) => {
                    *state = State::Idle;
                    shell.invalidate_layout();
                    if !matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
                        shell.request_redraw();
                    }
                }
                _ => {}
            }
        }

        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &widget::Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &widget::Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut widget::Tree,
        layout: Layout<'b>,
        _renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, iced::Theme, iced::Renderer>> {
        let state = tree.state.downcast_ref::<State>();
        let cursor_position = match *state {
            State::Open { cursor_position } => cursor_position,
            _ => return None,
        };

        let mut children = tree.children.iter_mut();
        let content = self.content.as_widget_mut().overlay(
            children.next().unwrap(),
            layout,
            _renderer,
            viewport,
            translation,
        );
        let tooltip_tree = children.next().unwrap();
        let tooltip = Some(overlay::Element::new(Box::new(Overlay {
            position: layout.position() + translation,
            tooltip: &mut self.tooltip,
            tree: tooltip_tree,
            cursor_position,
            content_bounds: layout.bounds(),
            gap: self.gap,
            padding: self.padding,
        })));

        if content.is_some() || tooltip.is_some() {
            Some(
                overlay::Group::with_children(content.into_iter().chain(tooltip).collect())
                    .overlay(),
            )
        } else {
            None
        }
    }

    fn operate(
        &mut self,
        tree: &mut widget::Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                layout,
                renderer,
                operation,
            );
        });
    }
}

impl<'a, Message> From<CursorTooltip<'a, Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(tooltip: CursorTooltip<'a, Message>) -> Element<'a, Message> {
        Element::new(tooltip)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum State {
    #[default]
    Idle,
    Hovered {
        at: Instant,
    },
    Open {
        cursor_position: Point,
    },
}

/// Zed 同款定位：气泡从 `cursor + (1,1)` 开始，右/下越界翻到左/上，最后 clamp 进视口。
fn position_from_cursor(
    cursor: Point,
    tooltip: Size,
    viewport: Rectangle,
    gap: f32,
    padding: f32,
) -> Point {
    let mut x = cursor.x + CURSOR_OFFSET + gap + padding;
    let mut y = cursor.y + CURSOR_OFFSET + gap + padding;

    if x + tooltip.width > viewport.x + viewport.width - VIEWPORT_MARGIN {
        x = cursor.x - tooltip.width - CURSOR_OFFSET - gap - padding;
    }
    if y + tooltip.height > viewport.y + viewport.height - VIEWPORT_MARGIN {
        y = cursor.y - tooltip.height - CURSOR_OFFSET - gap - padding;
    }

    x = x.max(viewport.x + VIEWPORT_MARGIN);
    y = y.max(viewport.y + VIEWPORT_MARGIN);
    if x + tooltip.width > viewport.x + viewport.width - VIEWPORT_MARGIN {
        x = viewport.x + viewport.width - tooltip.width - VIEWPORT_MARGIN;
    }
    if y + tooltip.height > viewport.y + viewport.height - VIEWPORT_MARGIN {
        y = viewport.y + viewport.height - tooltip.height - VIEWPORT_MARGIN;
    }

    Point::new(x, y)
}

struct Overlay<'a, 'b, Message> {
    position: Point,
    tooltip: &'b mut Element<'a, Message>,
    tree: &'b mut widget::Tree,
    cursor_position: Point,
    content_bounds: Rectangle,
    gap: f32,
    padding: f32,
}

impl<Message> overlay::Overlay<Message, iced::Theme, iced::Renderer> for Overlay<'_, '_, Message>
where
    Message: Clone,
{
    fn layout(&mut self, renderer: &iced::Renderer, bounds: Size) -> layout::Node {
        let viewport = Rectangle::with_size(bounds);
        let tooltip_layout = self.tooltip.as_widget_mut().layout(
            self.tree,
            renderer,
            &layout::Limits::new(Size::ZERO, viewport.size()).shrink(Padding::new(self.padding)),
        );
        let size = tooltip_layout.bounds().size();

        let translation = self.position - self.content_bounds.position();
        let tooltip_position = position_from_cursor(
            self.cursor_position + translation,
            size,
            viewport,
            self.gap,
            self.padding,
        );
        let tooltip_bounds = Rectangle {
            x: tooltip_position.x - self.padding,
            y: tooltip_position.y - self.padding,
            width: size.width + self.padding * 2.0,
            height: size.height + self.padding * 2.0,
        };

        layout::Node::with_children(
            tooltip_bounds.size(),
            vec![tooltip_layout.translate(Vector::new(self.padding, self.padding))],
        )
        .translate(Vector::new(tooltip_bounds.x, tooltip_bounds.y))
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor_position: mouse::Cursor,
    ) {
        self.tooltip.as_widget().draw(
            self.tree,
            renderer,
            theme,
            style,
            layout.children().next().unwrap(),
            cursor_position,
            &Rectangle::with_size(Size::INFINITE),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn viewport() -> Rectangle {
        Rectangle::with_size(Size::new(1000.0, 800.0))
    }

    #[test]
    fn tooltip_appears_below_and_right_of_cursor() {
        let p = position_from_cursor(
            Point::new(200.0, 300.0),
            Size::new(80.0, 40.0),
            viewport(),
            6.0,
            5.0,
        );
        assert!(p.x > 200.0, "气泡应在光标右侧");
        assert!(p.y > 300.0, "气泡应在光标下方");
    }

    #[test]
    fn near_right_edge_flips_to_left() {
        let p = position_from_cursor(
            Point::new(980.0, 300.0),
            Size::new(80.0, 40.0),
            viewport(),
            0.0,
            0.0,
        );
        assert!(p.x + 80.0 <= 1000.0, "右越界时气泡应翻到左侧");
        assert!(p.x < 980.0);
    }

    #[test]
    fn near_bottom_edge_flips_above() {
        let p = position_from_cursor(
            Point::new(200.0, 790.0),
            Size::new(80.0, 40.0),
            viewport(),
            0.0,
            0.0,
        );
        assert!(p.y + 40.0 <= 800.0, "下越界时气泡应翻到上方");
        assert!(p.y < 790.0);
    }

    #[test]
    fn tooltip_stays_within_viewport() {
        let p = position_from_cursor(
            Point::new(999.0, 799.0),
            Size::new(200.0, 100.0),
            viewport(),
            20.0,
            10.0,
        );
        assert!(p.x >= 0.0 && p.x + 200.0 <= 1000.0);
        assert!(p.y >= 0.0 && p.y + 100.0 <= 800.0);
    }
}
