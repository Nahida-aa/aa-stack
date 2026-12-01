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

    /// tooltip 跟随光标展开（iced Position::FollowCursor 按光标定位；
    /// Zed 的 tooltip 也同样跟随鼠标，而非钉在按钮上方）。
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
        // Zed 的 tooltip 跟随鼠标（gpui 在 cursor+(1,1) 处定位，空间不足时翻转）；
        // iced 的 FollowCursor 同样按光标定位（y = cursor.y - height）。
        // 默认 Top 是相对锚点正上方居中，留给不需要跟随的场景。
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
            // Zed gpui DEFAULT_TOOLTIP_SHOW_DELAY = 500ms：避免鼠标划过工具栏
            // 时闪出一串 tooltip。iced 默认 0ms，这里显式对齐。
            .delay(std::time::Duration::from_millis(500))
            .into()
    }
}

/// 给任意元素挂一个 tooltip（list_header 等组件用）。
/// `follow_cursor` 为 true 时气泡跟随光标（Zed 的 tooltip 同款语义）。
pub fn tooltip<'a, Message: Clone + 'a>(
    theme: &'a AppTheme,
    content: impl Into<Element<'a, Message>>,
    label: impl Into<String>,
    follow_cursor: bool,
) -> Element<'a, Message> {
    let tooltip = Tooltip::new(content, label);
    if follow_cursor {
        tooltip.follow_cursor().into_element(theme)
    } else {
        tooltip.into_element(theme)
    }
}
