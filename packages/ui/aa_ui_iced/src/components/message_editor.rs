//! agent 消息编辑器的多行编辑区 —— 对应 Zed `MessageEditor` / iced-kit composer。
//!
//! 底层用 iced `text_editor`，样式取 `editor_background`（和编辑器/终端同色）。

use aa_theme_iced::Theme as AppTheme;
use iced::widget::text_editor;
use iced::Element;

pub fn message_editor<'a, Message: Clone + 'a>(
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
        // Zed message_editor.rs:2122：agent_buffer_font_size(12px) + 等宽 buffer font。
        .font(iced::Font::with_name("Lilex"))
        .size(12.0)
        // Zed buffer_line_height "comfortable" = 1.618 倍行高。
        .line_height(iced::advanced::text::LineHeight::Relative(1.618))
        // 长路径/URL 等单个「词」也要折行：WordOrGlyph（默认 Word 不会拆超长词）。
        .wrapping(iced::advanced::text::Wrapping::WordOrGlyph)
        .height(iced::Length::Fixed(
            // 12px × comfortable(1.618) ≈ 20px/行。
            (lines.clamp(min_lines, min_lines * 2) * 20) as f32,
        ))
        .placeholder(placeholder)
        .on_action(on_edit)
        // Zed message_editor 自身没有上下 padding；左 4 / 右 8（编辑器行另有 pt_1=4）。
        .padding(iced::Padding {
            top: 0.0,
            right: 8.0,
            bottom: 0.0,
            left: 4.0,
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

/// 加载 aa-stack 随附的字体：Lilex（编辑器等宽，Zed Mono 同源）与 IBM Plex Sans（UI）。
/// iced 按 family name 查找已加载字体。
pub fn load_fonts() -> iced::Task<()> {
    let lilex = iced::font::load(include_bytes!(
        "../../../../../assets/fonts/lilex/Lilex-Regular.ttf"
    ) as &'static [u8])
    .map(|result| {
        if let Err(error) = result {
            eprintln!("Lilex 字体加载失败：{error:?}");
        }
    });
    let plex = iced::font::load(include_bytes!(
        "../../../../../assets/fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf"
    ) as &'static [u8])
    .map(|result| {
        if let Err(error) = result {
            eprintln!("IBM Plex Sans 字体加载失败：{error:?}");
        }
    });
    iced::Task::batch([lilex, plex])
}
