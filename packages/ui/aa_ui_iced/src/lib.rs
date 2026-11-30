//! iced 侧的共享 UI 组件库 —— 对应 Zed 的 `crates/ui`。
//!
//! 与 `aa_ui_core`（框架无关的颜色算法、APCA 对比度）同一分工：本 crate 是**依赖
//! iced 的那一层**，gpui 侧对应的是 `aa_ui_zed`。两边组件**同名、同结构**，
//! 只是把 gpui 的 `Div`/`Entity` 换成 iced 的 `Element`/消息。
//!
//! 目前有线程侧边栏需要的 [`ThreadItem`] 与 [`ContextMenu`]，以及窗口标题栏的框架
//! [`TitleBar`]。其余组件
//! （`IconButton`、`List`、`Divider`……）等真有消费方再搬 —— 提前搬只会留下一堆
//! 没有调用方的空壳。
#![warn(missing_docs)]

pub mod components;

pub use components::ai::{AgentThreadStatus, ThreadItem};
pub use components::button::Button;
pub use components::context_chip::ContextChip;
pub use components::circular_progress::{CircularProgress, circular_progress};
pub use components::context_menu::{ContextMenu, ContextMenuEntry};
pub use components::copy_button::CopyButton;
pub use components::dropdown::Dropdown;
pub use components::disclosure::Disclosure;
pub use components::icon::{Icon, IconSize};
pub use components::list_header::ListHeader;
pub use components::icon_button::{IconButton, IconButtonShape, IconButtonStyle};
pub use components::divider::{Divider, DividerDirection};
pub use components::keybinding_hint::KeybindingHint;
pub use components::label::{Label, LabelSize, buffer_font, set_buffer_font};
pub use components::popover_menu::{PopoverAnchor, PopoverMenu};
pub use components::message_editor::{load_fonts, message_editor};
pub use components::settings_section_header::SettingsSectionHeader;
pub use components::settings_sub_section::SettingsSubSection;
pub use components::setting_item::SettingItem;
pub use components::banner::Banner;
pub use components::number_field::NumberField;
pub use components::picker::{Picker, font_picker, icon_theme_picker, ollama_model_picker, picker_menu, theme_picker};
pub use components::scrollable::Scrollable;
pub use components::settings_input_field::SettingsInputField;
pub use components::switch::Switch;
pub use components::tooltip::Tooltip;
pub use components::toast::{Toast, overlay as toast_overlay};
pub use components::tree_view_item::TreeViewItem;
pub use components::tooltip::tooltip;
pub use components::title_bar::{
    TitleBar, WindowButtonLayout, WindowControl, CAPTION_GROUP_PADDING, controls_group,
    controls_group_with_padding, platform_title_bar_height,
};
