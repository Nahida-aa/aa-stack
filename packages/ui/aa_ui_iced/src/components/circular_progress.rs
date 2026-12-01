//! 环形进度指示器 —— 对齐 Zed `crates/ui/src/components/progress/circular_progress.rs`。
//!
//! Zed 用 gpui canvas + PathBuilder 画两段 180° 弧组成整圆，并把它做成 builder 组件
//! （`.new().stroke_width().progress_color()`）。iced 侧按 iced-kit 风格：
//! builder struct + `into_element()` + 同名自由函数（参数少时用函数，链式配置用 struct）。
//! 进度弧从 12 点方向顺时针增长。

use iced::widget::canvas;
use iced::{Color, Element, Length, Rectangle, mouse};
use std::f32::consts::PI;

/// 绘制参数。做成 Program（而不是每次重建 Element）让 iced 能缓存几何。
#[derive(Debug, Clone, Copy)]
struct Ring {
    ratio: f32,
    stroke_width: f32,
    bg_color: Color,
    progress_color: Color,
}

impl<Message> canvas::Program<Message> for Ring {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let center = frame.center();
        let radius = (bounds.width.min(bounds.height) / 2.0 - self.stroke_width).max(1.0);

        // 背景整圆（左端点起、两段弧合成 360°，和 Zed 一样）。
        let track = canvas::Path::new(|path| {
            path.arc(canvas::path::Arc {
                center,
                radius,
                start_angle: iced::Radians(0.0),
                end_angle: iced::Radians(2.0 * PI),
            });
        });
        frame.stroke(
            &track,
            canvas::Stroke {
                width: self.stroke_width,
                style: canvas::Style::Solid(self.bg_color),
                ..Default::default()
            },
        );

        // 前景进度弧：12 点起顺时针。
        if self.ratio > 0.0 {
            let start = -PI / 2.0;
            let end = start + 2.0 * PI * self.ratio.min(1.0);
            let progress = canvas::Path::new(|path| {
                path.arc(canvas::path::Arc {
                    center,
                    radius,
                    start_angle: iced::Radians(start),
                    end_angle: iced::Radians(end),
                });
            });
            frame.stroke(
                &progress,
                canvas::Stroke {
                    width: self.stroke_width,
                    style: canvas::Style::Solid(self.progress_color),
                    line_cap: canvas::LineCap::Round,
                    ..Default::default()
                },
            );
        }
        vec![frame.into_geometry()]
    }
}

/// 环形进度 builder（6 个参数，按 iced-kit 风格用 struct + 链式配置）。
///
/// Zed 同名组件：`crates/ui/src/components/progress/circular_progress.rs`。
#[derive(Debug, Clone, Copy)]
pub struct CircularProgress {
    value: f32,
    max_value: f32,
    size: f32,
    stroke_width: f32,
    bg_color: Color,
    progress_color: Color,
}

impl CircularProgress {
    /// 创建环形进度：当前值、上限、外框边长。
    pub fn new(value: f32, max_value: f32, size: f32) -> Self {
        Self {
            value,
            max_value,
            size,
            stroke_width: 4.0,
            bg_color: Color::from_rgba(0.5, 0.5, 0.5, 0.2),
            progress_color: Color::from_rgb(0.3, 0.6, 0.9),
        }
    }

    /// 设置当前值。
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    /// 设置上限。
    pub fn max_value(mut self, max_value: f32) -> Self {
        self.max_value = max_value;
        self
    }

    /// 设置外框边长（直径）。
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// 设置环线宽度。
    pub fn stroke_width(mut self, stroke_width: f32) -> Self {
        self.stroke_width = stroke_width;
        self
    }

    /// 设置底环颜色。
    pub fn bg_color(mut self, color: Color) -> Self {
        self.bg_color = color;
        self
    }

    /// 设置进度环颜色。
    pub fn progress_color(mut self, color: Color) -> Self {
        self.progress_color = color;
        self
    }

    /// 转成 iced Element。
    pub fn into_element<'a, Message: 'a>(self) -> Element<'a, Message> {
        let ratio = if self.max_value > 0.0 {
            self.value / self.max_value
        } else {
            0.0
        };
        canvas::Canvas::new(Ring {
            ratio,
            stroke_width: self.stroke_width,
            bg_color: self.bg_color,
            progress_color: self.progress_color,
        })
        .width(Length::Fixed(self.size))
        .height(Length::Fixed(self.size))
        .into()
    }
}

impl<'a, Message: 'a> From<CircularProgress> for Element<'a, Message> {
    fn from(progress: CircularProgress) -> Self {
        progress.into_element()
    }
}

/// 同名自由函数：参数齐全时直接用（等价于 builder 的 `new(...).into_element()`）。
pub fn circular_progress<'a, Message: 'a>(
    value: f32,
    max: f32,
    size: f32,
    stroke_width: f32,
    bg_color: Color,
    progress_color: Color,
) -> Element<'a, Message> {
    CircularProgress::new(value, max, size)
        .stroke_width(stroke_width)
        .bg_color(bg_color)
        .progress_color(progress_color)
        .into_element()
}
