//! 空状态 —— 对应 Zed `crates/ui/src/components/project_empty_state.rs`。
//!
//! Zed 的线程侧边栏（`ProjectEmptyState::new("Threads Sidebar")`）和项目面板
//! （`new("Project Panel")`）共用同一个组件，只有 label 与按钮回调不同。
//! 这里照搬这个结构：消费方传 label / 意图，组件不持有应用状态。

use aa_theme_iced::Theme as AppTheme;
use iced::{Alignment, Element, Length};

use super::button::Button;
use super::divider::Divider;

/// 「还没有项目」时的统一空状态。
pub struct ProjectEmptyState<Message> {
    label: String,
    on_open_project: Option<Message>,
    on_clone_repo: Option<Message>,
    id: Option<iced::widget::Id>,
}

impl<'a, Message: Clone + 'a> ProjectEmptyState<Message> {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            on_open_project: None,
            on_clone_repo: None,
            id: None,
        }
    }

    /// Open Project 按钮的消息。
    pub fn on_open_project(mut self, message: Message) -> Self {
        self.on_open_project = Some(message);
        self
    }

    /// Clone Repository 按钮的消息。没实现克隆能力就不传，按钮与 "or" 分隔不渲染。
    pub fn on_clone_repo(mut self, message: Message) -> Self {
        self.on_clone_repo = Some(message);
        self
    }

    /// 供 iced_test 定位的 Id。
    pub fn id(mut self, id: impl Into<iced::widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn into_element(self, theme: &'a AppTheme) -> Element<'a, Message> {
        let colors = theme.colors();
        let mut content = iced::widget::column![
            iced::widget::text(format!(
                "Choose one of the options below to use the {}",
                self.label
            ))
            .size(13.)
            .color(colors.text_muted),
        ]
        .spacing(8)
        .align_x(Alignment::Center);

        if let Some(message) = self.on_open_project {
            content = content.push(Button::new("Open Project", Some(message)).into_element(theme));
        }

        if let Some(message) = self.on_clone_repo {
            let or_row = iced::widget::row![
                Divider::horizontal().into_element::<Message>(theme),
                iced::widget::text("or").size(12.).color(colors.text_muted),
                Divider::horizontal().into_element::<Message>(theme),
            ]
            .spacing(8)
            .align_y(Alignment::Center);
            content = content.push(or_row);
            content =
                content.push(Button::new("Clone Repository", Some(message)).into_element(theme));
        }

        let mut element = iced::widget::container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill);
        if let Some(id) = self.id {
            element = element.id(id);
        }
        element.into()
    }
}
