//! 分隔线 —— 对应 Zed `ui::Divider`。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::rule;
use iced::Element;

/// 方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DividerDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// 同名自由函数：默认水平分隔线（等价于 `Divider::horizontal().into_element(theme)`）。
pub fn divider<'a, Message: Clone + 'a>(theme: &'a AppTheme) -> Element<'a, Message> {
    Divider::horizontal().into_element(theme)
}

/// 1px 分隔线。
pub struct Divider {
    direction: DividerDirection,
    color: Option<iced::Color>,
    dashed: bool,
}

impl Divider {
    pub fn horizontal() -> Self {
        Self {
            direction: DividerDirection::Horizontal,
            color: None,
            dashed: false,
        }
    }

    /// 水平虚线（对应 Zed `Divider::horizontal_dashed()`，dash 4px / gap 2px）。
    pub fn horizontal_dashed() -> Self {
        Self {
            direction: DividerDirection::Horizontal,
            color: None,
            dashed: true,
        }
    }

    pub fn vertical() -> Self {
        Self {
            direction: DividerDirection::Vertical,
            color: None,
            dashed: false,
        }
    }

    /// Zed `DividerColor::BorderFaded` 用主题 `border_variant` 近似。
    pub fn faded(mut self) -> Self {
        self.color = None;
        self
    }

    pub fn color(mut self, color: iced::Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn into_element<'a, Message: Clone + 'a>(
        self,
        theme: &'a AppTheme,
    ) -> Element<'a, Message> {
        let colors = theme.colors();
        let color = self.color.unwrap_or(colors.border_variant);
        if self.dashed && self.direction == DividerDirection::Horizontal {
            // iced 的 rule 只有实线；虚线走 canvas（Zed 同款 dash 段）。
            return iced::widget::canvas(DashedLine { color })
                .width(iced::Length::Fill)
                .height(1.0)
                .into();
        }
        let line = match self.direction {
            DividerDirection::Horizontal => rule::horizontal(1.0),
            DividerDirection::Vertical => rule::vertical(1.0),
        };
        line.style(move |_| rule::Style {
            color,
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        })
        .into()
    }
}

/// 水平虚线画布 —— 对应 Zed `Divider::horizontal_dashed()`（dash 4px / gap 2px）。
struct DashedLine {
    color: iced::Color,
}

impl<Message> iced::widget::canvas::Program<Message> for DashedLine {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<iced::widget::canvas::Geometry> {
        use iced::widget::canvas::{Frame, LineDash, Path, Stroke};
        let mut frame = Frame::new(renderer, bounds.size());
        let path = Path::line(
            iced::Point::new(0.0, 0.5),
            iced::Point::new(bounds.width, 0.5),
        );
        frame.stroke(
            &path,
            Stroke {
                line_dash: LineDash {
                    segments: &[4.0, 2.0],
                    offset: 0,
                },
                ..Stroke::default()
                    .with_color(self.color)
                    .with_width(1.0)
            },
        );
        vec![frame.into_geometry()]
    }
}
