//! 选择器 —— 对应 Zed settings_ui 里的各种 picker（theme / font / icon theme / ollama model）。
//!
//! 触发器用 [`Dropdown`](super::dropdown::Dropdown)，菜单用 [`ContextMenu`]
//! 的勾选条目（对应 Zed `EnumVariantDropdown` + `toggleable_entry`）。

use aa_theme_iced::Theme as AppTheme;
use iced::Point;
use iced::Element;

use crate::components::context_menu::{ContextMenu, ContextMenuEntry};
use crate::components::dropdown::Dropdown;

/// picker 的触发器（显示当前选项文字）。
pub struct Picker<Message> {
    label: String,
    on_open: Message,
}

impl<Message: Clone> Picker<Message> {
    pub fn new(label: impl Into<String>, on_open: Message) -> Self {
        Self {
            label: label.into(),
            on_open,
        }
    }

    pub fn into_element<'a>(self, theme: &'a AppTheme) -> Element<'a, Message>
    where
        Message: 'a,
    {
        Dropdown::new(self.label, self.on_open).into_element(theme)
    }
}

/// 构造 picker 的菜单；`options` 与 `messages` 一一对应，`selected` 项画 ✓。
pub fn picker_menu<Message: Clone>(
    position: Point,
    options: &[String],
    selected: Option<usize>,
    messages: Vec<Message>,
) -> ContextMenu<Message> {
    let mut menu = ContextMenu::new(position);
    for (index, label) in options.iter().enumerate() {
        menu = menu.entry(
            ContextMenuEntry::new(label.clone())
                .selected(Some(index) == selected)
                .on_press(messages[index].clone()),
        );
    }
    menu
}

/// Zed `theme_picker` 的同款触发器（选项由宿主提供）。
pub fn theme_picker<'a, Message: Clone + 'a>(
    current: impl Into<String>,
    on_open: Message,
    theme: &'a AppTheme,
) -> Element<'a, Message> {
    Picker::new(current, on_open).into_element(theme)
}

/// Zed `font_picker`。
pub fn font_picker<'a, Message: Clone + 'a>(
    current: impl Into<String>,
    on_open: Message,
    theme: &'a AppTheme,
) -> Element<'a, Message> {
    Picker::new(current, on_open).into_element(theme)
}

/// Zed `icon_theme_picker`。
pub fn icon_theme_picker<'a, Message: Clone + 'a>(
    current: impl Into<String>,
    on_open: Message,
    theme: &'a AppTheme,
) -> Element<'a, Message> {
    Picker::new(current, on_open).into_element(theme)
}

/// Zed `render_ollama_model_picker`。
pub fn ollama_model_picker<'a, Message: Clone + 'a>(
    current: impl Into<String>,
    on_open: Message,
    theme: &'a AppTheme,
) -> Element<'a, Message> {
    Picker::new(current, on_open).into_element(theme)
}
