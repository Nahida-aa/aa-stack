//! Zed 风格 tooltip —— 对应 `crates/ui/src/components/tooltip.rs`。
//!
//! Zed：`elevation_2`（elevated_surface_background + border_variant + shadow）、
//! 14px `text`、px_2 py_1、500ms 延迟、跟随鼠标。iced 的 `Tooltip` 负责延迟与定位，
//! 这里只补 Zed 的视觉令牌。

use std::time::Duration;

use aa_theme_iced::Theme as AppTheme;
use iced::widget::{Tooltip, container, text, tooltip::Position};
use iced::{Border, Element};

/// 给任意元素挂一个 Zed 风格提示。
pub fn tooltip<'a, Message: Clone + 'a>(
    theme: &'a AppTheme,
    content: impl Into<Element<'a, Message>>,
    label: impl Into<String>,
) -> Element<'a, Message> {
    let colors = theme.colors();
    let bubble = container(text(label.into()).size(14.0).color(colors.text))
        .padding(iced::Padding { top: 4.0, right: 8.0, bottom: 4.0, left: 8.0 })
        .style(move |_| container::Style {
            background: Some(colors.elevated_surface_background.into()),
            border: Border {
                color: colors.border_variant,
                width: 1.0,
                radius: 4.0.into(),
            },
            shadow: iced::Shadow {
                color: iced::Color::TRANSPARENT,
                offset: iced::Vector::new(0.0, 2.0),
                blur_radius: 8.0,
            },
            ..container::Style::default()
        });

    Tooltip::new(content, bubble, Position::Bottom)
        .delay(Duration::from_millis(500))
        .into()
}
