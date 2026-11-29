//! 树形列表项 —— 对应 Zed `crates/ui/src/components/tree_view_item.rs`。
//!
//! 设置窗口左侧导航用的两级行：root 行带展开箭头，子行带缩进竖线。
//! 尺寸/取色照 Zed：h=28px、pl_0p5=2px、pr_1=4px、gap_2=8px、
//! rounded_sm=4px、选中底色 `element_active`、hover `element_hover`。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::{Space, button, container, row, text};
use iced::{Alignment, Element, Length};

use crate::components::icon::{Icon, IconSize};

/// 一个树形条目。
pub struct TreeViewItem<Message> {
    label: String,
    /// 0 = root（画箭头），>0 = 子项（画缩进竖线）。
    indent: usize,
    /// Some = 可展开，bool 为当前展开态。
    expanded: Option<bool>,
    selected: bool,
    on_press: Option<Message>,
    on_toggle: Option<Message>,
}

impl<Message: Clone> TreeViewItem<Message> {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            indent: 0,
            expanded: None,
            selected: false,
            on_press: None,
            on_toggle: None,
        }
    }

    /// 层级（0 = root）。
    pub fn indent(mut self, indent: usize) -> Self {
        self.indent = indent;
        self
    }

    /// root 行的展开态；传了才会画箭头。
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    pub fn on_toggle(mut self, message: Message) -> Self {
        self.on_toggle = Some(message);
        self
    }

    pub fn into_element<'a>(self, theme: &'a AppTheme) -> Element<'a, Message>
    where
        Message: 'a,
    {
        let colors = theme.colors();
        let selected = self.selected;
        // Zed：pl_0p5 = 2px、pr_1 = 4px、gap_2 = 8px、h = 28px。
        let mut content = row![]
            .height(28.0)
            .align_y(Alignment::Center)
            .spacing(8.0)
            .padding(iced::Padding {
                top: 0.0,
                right: 4.0,
                bottom: 0.0,
                // 视觉对齐：按钮离行左边缘比 Zed 的 pl_0p5(2px) 再远一档。
                left: 4.0,
            });

        if let Some(expanded) = self.expanded {
            // Zed Disclosure = IconButton(Small 14px + px_1 左右各 4px) = 22px。
            // 裸 Icon 会让 label 左移 8px，和 Zed 对不上。
            let icon: Element<'a, Message> = Icon::new(if expanded {
                aa_icons::IconName::ChevronDown
            } else {
                aa_icons::IconName::ChevronRight
            })
            .size(IconSize::Small)
            .color(colors.text_muted)
            .into_element(theme);
            // Zed Disclosure IconButton = 22x22（icon 14 + px_1*2，高 22），
            // 在 28px 的行里垂直居中，不是撑满行高。
            let chevron = container(icon)
                .width(22.0)
                .height(22.0)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center);
            if let Some(toggle) = self.on_toggle {
                // Zed Disclosure = IconButton：hover 时按钮自身有底色。
                let element: Element<'a, Message> = button(chevron)
                    .padding(0)
                    .on_press(toggle)
                    .style(move |_, status| button::Style {
                        background: match status {
                            button::Status::Hovered | button::Status::Pressed => {
                                Some(iced::Background::Color(colors.ghost_element_hover))
                            }
                            _ => None,
                        },
                        border: iced::Border {
                            radius: 4.0.into(),
                            ..iced::Border::default()
                        },
                        ..button::Style::default()
                    })
                    .into();
                content = content.push(element);
            } else {
                content = content.push(chevron);
            }
        } else if self.indent > 0 {
            // Zed indentation_line：22px 盒子居中 1px 竖线，不是裸 1px。
            let line = container(Space::new().width(1.0).height(28.0))
                .style(move |_| container::Style {
                    background: Some(iced::Background::Color(iced::Color {
                        a: 0.5,
                        ..colors.border
                    })),
                    ..container::Style::default()
                });
            content = content.push(
                container(line)
                    .width(22.0)
                    .height(28.0)
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center),
            );
        }

        content = content.push(
            // Zed Label::new 用 TextSize::Default = 14px。
            text(self.label).size(14.).color(if selected {
                colors.text
            } else {
                colors.text_muted
            }),
        );

        // Zed：hover 用 element_hover；选中用 element_active@0.5 + border@0.4。
        let selected_border = iced::Color {
            a: 0.4,
            ..colors.border
        };
        let item = button(content)
            .width(Length::Fill)
            .height(28.0) // 显式固定行高，避免相邻行出现布局间隙
            .padding(0)
            .on_press_maybe(self.on_press)
            .style(move |_, status: button::Status| {
                let hovered = matches!(
                    status,
                    button::Status::Hovered | button::Status::Pressed
                );
                button::Style {
                background: if hovered {
                    Some(iced::Background::Color(colors.element_hover))
                } else if selected {
                    // gpui 的 opacity(0.5) 是**乘** alpha（0.30*0.5=0.15），
                    // 不是覆盖成 0.5——否则选中色和 element_hover 几乎一样。
                    Some(iced::Background::Color(iced::Color {
                        a: colors.element_active.a * 0.5,
                        ..colors.element_active
                    }))
                } else {
                    None
                },
                border: iced::Border {
                    // hover 时让边框环和底色同色，否则 iced 把背景画在 border
                    // 内侧、透明边框会显得高亮比选中态内缩一圈。
                    color: if hovered {
                        colors.element_hover
                    } else if selected {
                        selected_border
                    } else {
                        iced::Color::TRANSPARENT
                    },
                    width: 1.0,
                    radius: 4.0.into(),
                },
                    ..button::Style::default()
                }
            });
        item.into()
    }
}
