//! 列表分组头 —— 对应 Zed `ui::ListHeader` / `aa_ui_zed::components::list::ListHeader`。
//!
//! Zed Threads Sidebar 的项目标题行：`h(Tab::content_height)` = 31px、pl_2=8px、
//! pr_1p5=6px、标题 14px（非 active 用 `text_muted`）、折叠箭头紧跟标题、
//! 右侧是 `+` 与 `···` 图标按钮；hover `ghost_element_hover`、选中
//! `ghost_element_selected`。
//!
//! 整行 hover 由外层 `button` 的 `button::Status` 给出（和 `ThreadItem` / iced-kit 的
//! list row 一样），不通过消息绕回应用状态 —— hover 是技术状态，不归 App 持有。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::{button, row, text, Space};
use iced::{Alignment, Background, Color, Element, Length};

use super::disclosure::Disclosure;
use super::icon::IconSize;
use super::icon_button::{IconButton, IconButtonStyle};
use super::tooltip::tooltip;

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

    /// 当前 active 分组（只影响标题颜色，不画选中底色——Zed 项目头没有 selected 态）。
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// 整行点击（Zed 里就是 toggle collapse）；hover 底色由 `button::Status` 给出。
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

        let mut label_row = row![text(self.label).size(14.0).color(if selected {
            colors.text
        } else {
            colors.text_muted
        }),]
        .spacing(4.0)
        .align_y(Alignment::Center);
        if let Some(expanded) = self.expanded {
            label_row = label_row.push(Disclosure::new(self.theme, expanded).into_element());
        }

        // 右侧 `+` / `···` 是内层 button：它们各自捕获按下，不会触发整行的折叠。
        let mut actions = row![].spacing(1.0);
        if let Some(message) = self.on_new {
            let plus = IconButton::new(aa_icons::IconName::Plus, message)
                .icon_size(IconSize::Small)
                .style(IconButtonStyle::Element)
                .into_element(self.theme);
            // Zed 只有 `+` 有 tooltip；`···` 与折叠箭头都没有。
            actions = actions.push(tooltip(self.theme, plus, "Start New Agent Thread", true));
        }
        if let Some(message) = self.on_more {
            actions = actions.push(
                IconButton::new(aa_icons::IconName::Ellipsis, message)
                    .icon_size(IconSize::Small)
                    .style(IconButtonStyle::Element)
                    .into_element(self.theme),
            );
        }
        let actions: Element<'a, Message> = actions.into();

        let content: Element<'a, Message> =
            row![label_row, Space::new().width(Length::Fill), actions,]
                .height(31.0)
                .spacing(6.0)
                .align_y(Alignment::Center)
                .padding(iced::Padding {
                    top: 0.0,
                    right: 6.0,
                    bottom: 0.0,
                    left: 8.0,
                })
                .into();

        // 整行是一个 button：hover 底色直接走 button::Status，和 ThreadItem / iced-kit
        // 的 list row 同款。没有 on_press 时 Status 为 Disabled（不亮）—— 不可点的
        // 分组头不该伪装有 hover，也不需要调用方把 hover 消息绕回应用状态。
        let mut header = button(content)
            .padding(0)
            .width(Length::Fill)
            .style(move |_, status| button::Style {
                background: Some(Background::Color(match status {
                    button::Status::Hovered | button::Status::Pressed => colors.ghost_element_hover,
                    _ => Color::TRANSPARENT,
                })),
                ..button::Style::default()
            });
        if let Some(handler) = self.on_press {
            header = header.on_press(handler());
        }
        header.into()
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
        assert_eq!(
            ui.into_messages().collect::<Vec<_>>(),
            vec![Message::Toggle],
            "点行内应发出折叠消息"
        );
    }

    #[test]
    fn clicking_actions_does_not_toggle_the_row() {
        let mut ui = iced_test::simulator(header());
        // 右侧 `+`/`···` 是整行 button 的内层 button：它们自己捕获点击，
        // 不应冒泡成整行的折叠消息。tooltip 文字默认隐藏，按坐标点右端。
        let y = ui
            .find("my-project")
            .expect("找得到标题")
            .visible_bounds()
            .expect("标题可见")
            .center()
            .y;
        ui.point_at(iced::Point::new(1010.0, y));
        ui.simulate([
            iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
            iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                iced::mouse::Button::Left,
            )),
        ]);
        let messages = ui.into_messages().collect::<Vec<_>>();
        assert_eq!(messages.len(), 1, "右侧按钮应恰好发一条消息");
        assert!(
            matches!(&messages[0], Message::New | Message::More),
            "点右侧按钮只应发 New/More，不应混进 Toggle: {messages:?}"
        );
    }
}
