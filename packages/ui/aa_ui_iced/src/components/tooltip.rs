//! 浮层提示 —— 对应 Zed `ui::Tooltip`。
//!
//! 默认跟随光标、气泡出现在光标**右下方**（Zed `gpui window.rs:4251` 同款），
//! 由 [`super::cursor_tooltip::CursorTooltip`] 实现；`.anchor_to_target()` 则
//! 退回 iced 内置 tooltip（锚在元素上方）。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::tooltip::{self, Position};
use iced::Element;

/// tooltip 构建器 —— 不持有 theme，主题在 `into_element(theme)` 时传入。
pub struct Tooltip<'a, Message> {
    content: Element<'a, Message>,
    text: String,
    /// 快捷键提示（Zed `Tooltip::meta`，渲染成 Small muted 的第二行）。
    meta: Option<String>,
    /// 默认 false（跟随光标）；true 则锚在目标元素上方。
    anchored: bool,
}

impl<'a, Message: Clone + 'a> Tooltip<'a, Message> {
    pub fn new(content: impl Into<Element<'a, Message>>, text: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            text: text.into(),
            meta: None,
            anchored: false,
        }
    }

    /// 附加一段快捷键/meta 文字（Zed `Tooltip::meta`）。
    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    /// 改为锚在目标元素上方（默认跟随光标、出现在光标右下方）。
    pub fn anchor_to_target(mut self) -> Self {
        self.anchored = true;
        self
    }

    /// 用给定主题渲染。
    pub fn into_element(self, theme: &'a AppTheme) -> Element<'a, Message> {
        let bubble = bubble::<Message>(theme, self.text, self.meta);
        if !self.anchored {
            super::cursor_tooltip::CursorTooltip::new(self.content, bubble).into()
        } else {
            // iced 内置 tooltip 锚在元素上方；气泡外再加透明 padding 近似
            // Zed tooltip_container 的 pl_2/pt_2p5 避让偏移。
            let label = iced::widget::container(bubble).padding(iced::Padding {
                top: 10.0,
                right: 0.0,
                bottom: 0.0,
                left: 8.0,
            });
            tooltip::Tooltip::new(self.content, label, Position::Top)
                .gap(6.0)
                // Zed DEFAULT_TOOLTIP_SHOW_DELAY = 500ms（gpui div.rs:52）。
                .delay(std::time::Duration::from_millis(500))
                .into()
        }
    }
}

/// 构造气泡 element（Zed tooltip_container 样式），两种定位方式共用。
fn bubble<'a, Message: Clone + 'a>(
    theme: &'a AppTheme,
    text: String,
    meta: Option<String>,
) -> Element<'a, Message> {
    let colors = theme.colors();
    // Zed Tooltip::render：title 一行（max_w_72 = 72rem = 1152px），meta 单独一行（Small muted）。
    let mut content = iced::widget::column![].spacing(4);
    content = content.push(
        iced::widget::container(iced::widget::text(text).size(14.).color(colors.text))
            .max_width(1152.0),
    );
    if let Some(meta) = meta {
        content = content.push(
            iced::widget::container(iced::widget::text(meta).size(12.).color(colors.text_muted))
                .max_width(1152.0),
        );
    }
    iced::widget::container(content)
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
        })
        .into()
}

/// 同名自由函数：默认 Zed 风格（跟随光标、光标右下方）的快捷方式。
pub fn tooltip<'a, Message: Clone + 'a>(
    theme: &'a AppTheme,
    content: impl Into<Element<'a, Message>>,
    label: impl Into<String>,
) -> Element<'a, Message> {
    Tooltip::new(content, label).into_element(theme)
}
