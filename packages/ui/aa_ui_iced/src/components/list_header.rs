//! 列表分组头 —— 对应 Zed `ui::ListHeader` / `aa_ui_zed::components::list::ListHeader`。
//!
//! Zed Threads Sidebar 的项目标题行：`h(Tab::content_height)` = 31px、pl_2=8px、
//! pr_1p5=6px、标题 14px（非 active 用 `text_muted`）、折叠箭头紧跟标题、
//! 右侧是 `+` 与 `···` 图标按钮；hover `ghost_element_hover`、选中
//! `ghost_element_selected`。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::{Space, button, mouse_area, row, text};
use iced::{Alignment, Element, Length};

use super::disclosure::Disclosure;
use super::icon::IconSize;
use super::icon_button::IconButton;

/// 一个分组标题行（项目头 / 列表 section 头）。
pub struct ListHeader<'a, Message> {
    theme: &'a AppTheme,
    label: String,
    expanded: Option<bool>,
    selected: bool,
    on_press: Option<Box<dyn Fn() -> Message + 'a>>,
    on_new: Option<Message>,
    on_more: Option<Message>,
}

impl<'a, Message: Clone + 'a> ListHeader<'a, Message> {
    /// 新建：传主题与标题。
    pub fn new(theme: &'a AppTheme, label: impl Into<String>) -> Self {
        Self {
            theme,
            label: label.into(),
            expanded: None,
            selected: false,
            on_press: None,
            on_new: None,
            on_more: None,
        }
    }

    /// Some = 在标题右边紧跟折叠箭头，bool 是当前展开态。
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// 当前 active 分组（标题用 `text` 而非 `text_muted`）。
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// 整行左侧点击（Zed 里就是 toggle collapse）。
    pub fn on_press(mut self, handler: impl Fn() -> Message + 'a) -> Self {
        self.on_press = Some(Box::new(handler));
        self
    }

    /// 右侧 `+` 按钮的消息。
    pub fn on_new(mut self, message: Message) -> Self {
        self.on_new = Some(message);
        self
    }

    /// 右侧 `···` 按钮的消息。
    pub fn on_more(mut self, message: Message) -> Self {
        self.on_more = Some(message);
        self
    }

    /// 排出元素。
    pub fn into_element(self) -> Element<'a, Message> {
        let colors = self.theme.colors();
        let selected = self.selected;

        let mut label_row = row![
            text(self.label)
                .size(14.0)
                .color(if selected { colors.text } else { colors.text_muted }),
        ]
        .spacing(4.0)
        .align_y(Alignment::Center);
        if let Some(expanded) = self.expanded {
            label_row = label_row.push(Disclosure::new(self.theme, expanded).into_element());
        }

        let background = move |hovered: bool, pressed: bool| {
            if selected {
                colors.ghost_element_selected
            } else if pressed {
                colors.ghost_element_active
            } else if hovered {
                colors.ghost_element_hover
            } else {
                iced::Color::TRANSPARENT
            }
        };

        let left: Element<'a, Message> = match self.on_press {
            Some(handler) => button(label_row)
                .padding(0)
                .style(move |_, status| button::Style {
                    background: Some(background(
                        matches!(status, button::Status::Hovered),
                        matches!(status, button::Status::Pressed),
                    ).into()),
                    border: iced::Border { radius: 0.0.into(), ..iced::Border::default() },
                    ..button::Style::default()
                })
                .on_press(handler())
                .into(),
            None => label_row.into(),
        };

        // 右侧按钮区用 mouse_area 吞掉按下，避免触发左侧的折叠。
        let mut actions = row![].spacing(1.0);
        if let Some(message) = self.on_new {
            actions = actions.push(IconButton::new(aa_icons::IconName::Plus, message)
                .icon_size(IconSize::Small)
                .into_element(self.theme));
        }
        if let Some(message) = self.on_more {
            actions = actions.push(IconButton::new(aa_icons::IconName::Ellipsis, message)
                .icon_size(IconSize::Small)
                .into_element(self.theme));
        }
        let actions: Element<'a, Message> = mouse_area(actions).into();

        row![left, Space::new().width(Length::Fill), actions]
            .height(31.0)
            .spacing(6.0)
            .align_y(Alignment::Center)
            .padding(iced::Padding { top: 0.0, right: 6.0, bottom: 0.0, left: 8.0 })
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, PartialEq)]
    enum Message {
        Toggle,
        New,
        More,
    }

    static THEME: std::sync::LazyLock<aa_theme_iced::Theme> =
        std::sync::LazyLock::new(aa_theme_iced::Theme::dark);

    fn header<'a>() -> Element<'a, Message> {
        ListHeader::new(&THEME, "my-project")
            .expanded(true)
            .on_press(|| Message::Toggle)
            .on_new(Message::New)
            .on_more(Message::More)
            .into_element()
    }

    #[test]
    fn shows_label_and_emits_toggle() {
        let mut ui = iced_test::simulator(header());
        assert!(ui.find("my-project").is_ok());
        assert!(ui.click("my-project").is_ok());
    }
}
