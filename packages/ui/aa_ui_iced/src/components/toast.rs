//! 底部 toast 浮层 —— 对应 Zed `ToastLayer`（`workspace/src/toast_layer.rs`）。
//!
//! Zed：workspace 末尾挂一层 absolute 覆盖物，底部居中、自动消失计时、
//! hover 暂停、中键关闭。iced 没有 absolute，用 Stack 叠一层 Fill 容器 +
//! `align_y(End)` 实现同样的「底部居中」。
//!
//! 计时/epoch 属于宿主状态，这里只负责画。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::{button, container, mouse_area, row, text};
use iced::{Alignment, Element, Fill};

use crate::components::icon::IconSize;

/// toast 的语义（Zed `MessageNotification` 的 Info / Error 图标）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastKind {
    #[default]
    Info,
    Error,
}

/// 一条 toast（Zed `ActiveToast` + `MessageNotification` 的显示部分）。
#[derive(Debug, Clone, PartialEq)]
pub struct Toast<Message> {
    pub message: String,
    /// 有值时显示 CopyButton（Zed `copy_text`，普通 Toast 不设）。
    pub copy_text: Option<String>,
    pub action: Option<(String, Message)>,
    pub kind: ToastKind,
}

impl<Message: Clone> Toast<Message> {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            copy_text: None,
            action: None,
            kind: ToastKind::Info,
        }
    }

    /// 错误通知：Error 图标 + 可复制原文（Zed workspace_error 那类）。
    pub fn error(message: impl Into<String>) -> Self {
        let message = message.into();
        Self {
            copy_text: Some(message.clone()),
            message,
            action: None,
            kind: ToastKind::Error,
        }
    }

    pub fn copy_text(mut self, text: impl Into<String>) -> Self {
        self.copy_text = Some(text.into());
        self
    }

    pub fn action(mut self, label: impl Into<String>, message: Message) -> Self {
        self.action = Some((label.into(), message));
        self
    }
}

/// 把 toast 排成覆盖物；没有 toast 时返回空元素。
pub fn overlay<'a, Message: Clone + 'a>(
    theme: &'a AppTheme,
    toast: Option<&'a Toast<Message>>,
    on_dismiss: Message,
    on_hover: impl Fn(bool) -> Message + 'a,
    on_copy: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    let Some(toast) = toast else {
        return container(iced::widget::Space::new())
            .width(Fill)
            .height(Fill)
            .into();
    };
    let colors = theme.colors();

    let mut content = row![].spacing(12).align_y(Alignment::Center);
    if toast.kind == ToastKind::Error {
        content = content.push(
            crate::components::icon::Icon::new(aa_icons::IconName::XCircle)
                .size(IconSize::Small)
                .color(colors.text_accent) // Zed Color::Error 近似
                .into_element(theme),
        );
    }
    content = content.push(text(toast.message.clone()).size(13.).color(colors.text));
    if let Some(copy_text) = &toast.copy_text {
        content = content.push(
            crate::components::copy_button::CopyButton::new(on_copy(copy_text.clone()))
                .into_element(theme),
        );
    }
    if let Some((label, message)) = &toast.action {
        content = content.push(
            button(text(label.clone()).size(12.))
                .on_press(message.clone())
                .padding([4, 8]),
        );
    }
    content = content.push(
        button(text("✕").size(12.))
            .on_press(on_dismiss.clone())
            .padding([4, 6]),
    );

    let card = container(content)
        .padding([10, 14])
        .style(move |_| container::Style {
            background: Some(iced::Background::Color(colors.elevated_surface_background)),
            border: iced::Border {
                color: colors.border_variant,
                width: 1.0,
                radius: 6.0.into(),
            },
            shadow: iced::Shadow {
                offset: iced::Vector::new(0., 4.),
                blur_radius: 16.,
                color: iced::Color::from_rgba(0., 0., 0., 0.35),
            },
            ..container::Style::default()
        });

    container(
        mouse_area(card)
            .on_enter(on_hover(true))
            .on_exit(on_hover(false))
            .on_middle_press(on_dismiss),
    )
    .width(Fill)
    .height(Fill)
    .align_x(Alignment::Center)
    .align_y(Alignment::End)
    .padding(iced::Padding {
        top: 0.0,
        right: 16.0,
        bottom: 24.0,
        left: 16.0,
    })
    .into()
}
