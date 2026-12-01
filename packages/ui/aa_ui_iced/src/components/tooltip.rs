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
        // Zed Tooltip::render：v_flex 里 title 一行（max_w_72），meta 单独一行
        // （Small muted）；title 用 text_ui（14px / colors.text）。
        // 我们没有 KeyBinding 那一段，所以内容行不需要 justify_between / gap_4。
        let mut content = iced::widget::column![].spacing(4);
        content = content.push(
            iced::widget::container(iced::widget::text(self.text).size(14.).color(colors.text))
                .max_width(576.0), // Zed max_w_72（72 * 8px）
        );
        if let Some(meta) = self.meta {
            content = content.push(
                iced::widget::container(
                    iced::widget::text(meta).size(12.).color(colors.text_muted),
                )
                .max_width(576.0),
            );
        }
        // Zed `tooltip_container`：气泡 py_1(4) / px_2(8)、rounded_lg(8)、
        // elevation_2（elevated_surface_background + border_variant 1px + 两层阴影）。
        let bubble = iced::widget::container(content)
            .padding(iced::Padding {
                top: 4.0,
                right: 8.0,
                bottom: 4.0,
                left: 8.0,
            })
            .style(move |_| iced::widget::container::Style {
                background: Some(iced::Background::Color(colors.elevated_surface_background)),
                border: iced::Border {
                    color: colors.border_variant,
                    width: 1.0,
                    radius: 8.0.into(),
                },
                shadow: iced::Shadow {
                    color: iced::Color::from_rgba(0.0, 0.0, 0.0, 0.12),
                    offset: iced::Vector::new(0.0, 2.0),
                    blur_radius: 3.0,
                },
                ..iced::widget::container::Style::default()
            });
        // 外层透明 div 的 pl_2(8) / pt_2p5(10)：让气泡避开鼠标指针，
        // 不要正好出现在光标下方（Zed tooltip_container 同款）。
        let label = iced::widget::container(bubble).padding(iced::Padding {
            top: 10.0,
            right: 0.0,
            bottom: 0.0,
            left: 8.0,
        });
        tooltip::Tooltip::new(self.content, label, self.position)
            .gap(6.0) // 气泡与锚点之间留一点空隙（iced-kit 同款）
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
