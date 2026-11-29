//! 浮层提示 —— 对应 Zed `ui::Tooltip`（底层用 iced 自带 tooltip）。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::tooltip::{self, Position};
use iced::Element;

pub struct Tooltip<'a, Message> {
    content: Element<'a, Message>,
    text: String,
    /// 快捷键提示（Zed `Tooltip::with_meta` 的第二段）。
    meta: Option<String>,
    /// 内部水平偏移在末尾（用于靠右按钮的提示偏左上）。
    trailing: bool,
    follow_cursor: bool,
}

impl<'a, Message: Clone + 'a> Tooltip<'a, Message> {
    pub fn new(content: impl Into<Element<'a, Message>>, text: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            text: text.into(),
            meta: None,
            trailing: false,
            follow_cursor: false,
        }
    }

    /// tooltip 从光标处向右上方展开（Zed 状态栏左侧按钮的观感）。
    pub fn follow_cursor(mut self) -> Self {
        self.follow_cursor = true;
        self
    }

    /// 把避让指针的水平 padding 放到末尾（提示整体偏左上）。
    pub fn trailing(mut self) -> Self {
        self.trailing = true;
        self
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
            trailing: self.trailing,
            follow_cursor: self.follow_cursor,
            position,
        }
    }

    pub fn into_element(self, theme: &'a AppTheme) -> Element<'a, Message> {
        // 状态栏在窗口底部：Zed tooltip y 翻到上方；左侧按钮 x 保持右移 → 右上。
        // iced 的 Top 是水平居中（正上方），FollowCursor 才是 cursor.x / cursor.y-height。
        let position = if self.follow_cursor {
            Position::FollowCursor
        } else {
            Position::Top
        };
        self.position(position).into_element(theme)
    }
}

pub struct TooltipPosition<'a, Message> {
    content: Element<'a, Message>,
    text: String,
    meta: Option<String>,
    trailing: bool,
    follow_cursor: bool,
    position: Position,
}

impl<'a, Message: Clone + 'a> TooltipPosition<'a, Message> {
    pub fn into_element(self, theme: &'a AppTheme) -> Element<'a, Message> {
        let colors = theme.colors();
        // Zed tooltip_container: pl_2 + pt_2p5（内部避开指针的 padding）。
        let mut label_row = iced::widget::row![]
            .spacing(8)
            .align_y(iced::Alignment::Center);
        if !self.trailing {
            label_row = label_row.push(iced::widget::Space::new().width(8.0));
        }
        label_row = label_row.push(
            // Zed Tooltip 标题走 text_ui（14px），meta 才是 Small(12px)。
            iced::widget::text(self.text).size(14.).color(colors.text),
        );
        if let Some(meta) = self.meta {
            label_row = label_row.push(crate::components::keybinding_hint::keycaps(meta, theme));
        }
        if self.trailing {
            label_row = label_row.push(iced::widget::Space::new().width(8.0));
        }
        let label = iced::widget::container(
            iced::widget::container(label_row).padding(iced::Padding {
                // tooltip_container: pt_2p5(10) + py_1(4)，pl_2(8) + px_2(8)。
                top: 14.0,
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
