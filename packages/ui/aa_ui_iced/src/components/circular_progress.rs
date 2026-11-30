//! 环形进度指示器 —— 对齐 Zed `crates/ui/src/components/progress/circular_progress.rs`。
//!
//! Zed 用 gpui canvas + PathBuilder 画两段 180° 弧组成整圆；
//! iced 侧用 `canvas::Program` + `canvas::path::Arc`（lyon 路径）实现同样的视觉。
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

/// 画一个环形进度。
///
/// - `value` / `max`：当前值与上限（`max <= 0` 时按 0 处理）
/// - `size`：外框边长（直径）
/// - `stroke_width`：环线宽度
/// - `bg_color` / `progress_color`：底环与进度环颜色
pub fn circular_progress<'a, Message: 'a>(
    value: f32,
    max: f32,
    size: f32,
    stroke_width: f32,
    bg_color: Color,
    progress_color: Color,
) -> Element<'a, Message> {
    let ratio = if max > 0.0 { value / max } else { 0.0 };
    canvas::Canvas::new(Ring {
        ratio,
        stroke_width,
        bg_color,
        progress_color,
    })
    .width(Length::Fixed(size))
    .height(Length::Fixed(size))
    .into()
}
