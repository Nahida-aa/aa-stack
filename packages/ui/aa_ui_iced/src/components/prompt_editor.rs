//! agent 输入框的多行编辑器 —— 对应 Zed `PromptEditor` / iced-kit composer。
//!
//! 底层用 iced `text_editor`，样式取 `editor_background`（和编辑器/终端同色）。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::text_editor;
use iced::Element;

pub fn prompt_editor<'a, Message: Clone + 'a>(
    id: iced::widget::Id,
    content: &'a text_editor::Content,
    placeholder: &'a str,
    on_edit: impl Fn(text_editor::Action) -> Message + 'a,
    // 当前草稿行数 + Zed agent.message_editor_min_lines（max = min*2）。
    lines: usize,
    min_lines: usize,
    theme: &'a AppTheme,
) -> Element<'a, Message> {
    let colors = theme.colors();
    text_editor(content)
        .id(id)
        .size(12.0)
        .height(iced::Length::Fixed(
            (lines.clamp(min_lines, min_lines * 2) * 18) as f32,
        ))
        .placeholder(placeholder)
        .on_action(on_edit)
        .padding(iced::Padding {
            top: 8.0,
            right: 10.0,
            bottom: 8.0,
            left: 10.0,
        })
        // Zed 的 message editor 没有自己的盒子：整条输入区提供 editor_background，
        // 编辑器本身透明无边框。
        .style(move |_, _| text_editor::Style {
            background: iced::Background::Color(iced::Color::TRANSPARENT),
            border: iced::Border::default(),
            placeholder: colors.text_placeholder,
            value: colors.text,
            selection: colors.text_accent,
        })
        .into()
}
