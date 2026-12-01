//! iced 侧的共享 UI 组件库 —— 对应 Zed 的 `crates/ui`。
//!
//! 与 `aa_ui_core`（框架无关的颜色算法、APCA 对比度）同一分工：本 crate 是**依赖
//! iced 的那一层**，gpui 侧对应的是 `aa_ui_zed`。两边组件**同名、同结构**，
//! 只是把 gpui 的 `Div`/`Entity` 换成 iced 的 `Element`/消息。
//!
//! 组件按 Zed `crates/ui/src/components` 分组，扁平 re-export 到 crate 根
//! （与 `iced::widget` 的「同名自由函数 + 同名模块/struct」风格一致）。
//! 覆盖按钮/菜单/输入/布局/消息编辑器/环形进度等，全部由消费方传入数据与意图，
//! 组件自身不持有应用语义状态。新增组件前读 aacode 的 `iced-components` 技能
//! 判定形态（自由函数 / builder / state+Message+view / Widget）。
#![warn(missing_docs)]

pub mod components;

pub use components::ai::{AgentThreadStatus, ThreadItem};
pub use components::button::{
    BUTTON_CONTENT_GAP, BUTTON_HEIGHT, BUTTON_PADDING_HORIZONTAL, BUTTON_ROUNDING, Button,
};
pub use components::context_chip::ContextChip;
pub use components::circular_progress::{CircularProgress, circular_progress};
pub use components::divider::{Divider, DividerDirection, divider};
pub use components::icon::{Icon, IconSize};
pub use components::label::{Label, LabelSize, buffer_font, label, set_buffer_font};
pub use components::switch::{Switch, switch};
pub use components::context_menu::{ContextMenu, ContextMenuEntry};
pub use components::copy_button::CopyButton;
pub use components::dropdown::Dropdown;
pub use components::disclosure::Disclosure;
pub use components::list_header::ListHeader;
pub use components::icon_button::{IconButton, IconButtonShape, IconButtonStyle};
pub use components::keybinding_hint::KeybindingHint;
pub use components::popover_menu::{PopoverAnchor, PopoverMenu};
pub use components::message_editor::{MessageEditor, load_fonts, message_editor};
pub use components::settings_section_header::SettingsSectionHeader;
pub use components::settings_sub_section::SettingsSubSection;
pub use components::setting_item::SettingItem;
pub use components::banner::Banner;
pub use components::number_field::NumberField;
pub use components::picker::{Picker, font_picker, icon_theme_picker, ollama_model_picker, picker_menu, theme_picker};
pub use components::project_empty_state::ProjectEmptyState;
pub use components::scrollable::Scrollable;
pub use components::settings_input_field::SettingsInputField;
pub use components::tooltip::{Tooltip, TooltipPosition, tooltip};
pub use components::toast::{Toast, overlay as toast, overlay as toast_overlay};
pub use components::tree_view_item::TreeViewItem;
pub use components::title_bar::{
    TitleBar, WindowButtonLayout, WindowControl, CAPTION_GROUP_PADDING, controls_group,
    controls_group_with_padding, platform_title_bar_height,
};
