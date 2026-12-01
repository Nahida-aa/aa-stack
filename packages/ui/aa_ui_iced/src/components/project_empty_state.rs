//! 空状态 —— 对应 Zed `crates/ui/src/components/project_empty_state.rs`。
//!
//! Zed 的线程侧边栏（`ProjectEmptyState::new("Threads Sidebar")`）和项目面板
//! （`new("Project Panel")`）共用同一个组件，只有 label 与按钮回调不同。
//! 这里照搬这个结构：消费方传 label / 意图，组件不持有应用状态。
//!
//! 样式逐项对齐 Zed `render()`：外层 p_4=16，内层 w_48=192 / gap_1=4，
//! 文案 LabelSize::Small + mb_2=8，两个按钮 full_width，"or" 为 XSmall，
//! 分隔线 DividerColor::Border，组件 id 默认 `empty-state-{label}`。

use aa_theme_iced::Theme as AppTheme;
use iced::{Alignment, Element, Length, Padding};

use super::button::Button;
use super::divider::Divider;
use super::label::{Label, LabelSize};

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

    /// 覆盖默认 Id（默认与 Zed 同款：`empty-state-{label}`）。
    pub fn id(mut self, id: impl Into<iced::widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn into_element(self, theme: &'a AppTheme) -> Element<'a, Message> {
        let colors = theme.colors();
        let label = format!(
            "Choose one of the options below to use the {}",
            self.label
        );
        // Zed 内层 v_flex 没设 items_center（默认左对齐），但各元素自己处理：
        // 文案 text_center、按钮 full_width+justify_center、"or" 行铺满。
        let mut content = iced::widget::column![]
            .width(192.0) // Zed w_48
            .spacing(4.0); // Zed gap_1
        // Zed `.mb_2()`（8px）在文案和第一个按钮之间，叠加 gap_1 后是 12px。
        content = content.push(
            iced::widget::container(
                Label::new(label)
                    .size(LabelSize::Small)
                    .color(colors.text_muted)
                    .center_text()
                    .into_element(theme),
            )
            .width(Length::Fill)
            .center_x(Length::Fill)
            .padding(Padding {
                bottom: 8.0,
                ..Padding::ZERO
            }),
        );

        if let Some(message) = self.on_open_project {
            content = content.push(
                // Zed Button 未设 label_size，用 Default=14px，比文案的 Small=12px 大。
                Button::new("Open Project", Some(message))
                    .label_size(LabelSize::Medium)
                    .full_width()
                    .into_element(theme),
            );
        }

        if let Some(message) = self.on_clone_repo {
            let or_row = iced::widget::row![
                Divider::horizontal().color(colors.border).into_element(theme),
                Label::new("or")
                    .size(LabelSize::XSmall)
                    .color(colors.text_muted)
                    .into_element(theme),
                Divider::horizontal().color(colors.border).into_element(theme),
            ]
            .width(Length::Fill) // Zed h_flex 在 192px 列里铺满
            .spacing(8.0) // Zed gap_2
            .align_y(Alignment::Center);
            content = content.push(or_row);
            content = content.push(
                Button::new("Clone Repository", Some(message))
                    .label_size(LabelSize::Medium)
                    .full_width()
                    .into_element(theme),
            );
        }

        let id = self
            .id
            .unwrap_or_else(|| iced::widget::Id::from(format!("empty-state-{}", self.label)));
        iced::widget::container(content)
            .id(id)
            .padding(16.0) // Zed p_4
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    }
}
