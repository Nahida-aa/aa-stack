//! 浮层提示 —— 对应 Zed `ui::Tooltip`（底层用 iced 自带 tooltip）。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::tooltip::{self, Position};
use iced::Element;

pub struct Tooltip<'a, Message> {
    content: Element<'a, Message>,
    text: String,
    /// 快捷键提示（Zed `Tooltip::with_meta` 的第二段）。
    meta: Option<String>,
}

impl<'a, Message: Clone + 'a> Tooltip<'a, Message> {
    pub fn new(content: impl Into<Element<'a, Message>>, text: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            text: text.into(),
            meta: None,
        }
    }

    /// 右侧附一段快捷键提示（渲染成键帽）。
    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    pub fn position(self, position: Position) -> TooltipPosition<'a, Message> {
        TooltipPosition {
            content: self.content,
            text: self.text,
            meta: self.meta,
            position,
        }
    }

    pub fn into_element(self, theme: &'a AppTheme) -> Element<'a, Message> {
        // Zed tooltip 原点 = 鼠标位置 + (1px, 1px)，即在指针右下方（window.rs:4253）。
        self.position(Position::Bottom).into_element(theme)
    }
}

pub struct TooltipPosition<'a, Message> {
    content: Element<'a, Message>,
    text: String,
    meta: Option<String>,
    position: Position,
}

impl<'a, Message: Clone + 'a> TooltipPosition<'a, Message> {
    pub fn into_element(self, theme: &'a AppTheme) -> Element<'a, Message> {
        let colors = theme.colors();
        // Zed tooltip_container: pl_2 + pt_2p5（内部避开指针的 padding）。
        let mut label_row = iced::widget::row![
            iced::widget::Space::new().width(8.0),
            iced::widget::text(self.text).size(12.).color(colors.text),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center);
        if let Some(meta) = self.meta {
            label_row = label_row.push(crate::components::keybinding_hint::keycaps(meta, theme));
        }
        let label = iced::widget::container(
            iced::widget::container(label_row).padding(iced::Padding {
                top: 10.0,
                right: 8.0,
                bottom: 4.0,
                left: 8.0,
            }),
        )
        .style(move |_| iced::widget::container::Style {
            background: Some(iced::Background::Color(colors.elevated_surface_background)),
            border: iced::Border {
                color: colors.border_variant,
                width: 1.0,
                radius: 4.0.into(),
            },
            ..iced::widget::container::Style::default()
        });
        tooltip::Tooltip::new(self.content, label, self.position)
            .gap(1.0) // Zed: mouse_position + (1px, 1px)
            .into()
    }
}


/// 给任意元素挂一个 tooltip（list_header 等组件用）。
pub fn tooltip<'a, Message: Clone + 'a>(
    theme: &'a AppTheme,
    content: impl Into<Element<'a, Message>>,
    label: impl Into<String>,
) -> Element<'a, Message> {
    Tooltip::new(content, label).into_element(theme)
}
