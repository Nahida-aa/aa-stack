//! 文字标签尺寸 —— 对应 Zed 的 `ui::LabelSize` / `TextSize`。

/// 标签文字尺寸 —— 与 zed `LabelSize` 同名，像素值取自 `TextSize` 的 rems 表
/// （Large 16 / Small 12 / XSmall 10，rem 基准 16px）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LabelSize {
    /// 16px
    Large,
    /// 12px（默认 —— 标题栏按钮都是这个档）
    #[default]
    Small,
    /// 14px（对应 Zed `TextSize::Default` / `LabelSize::Default`）。
    Medium,
    /// 10px
    XSmall,
}

impl LabelSize {
    /// 文字的像素字号。
    pub fn pixels(self) -> f32 {
        match self {
            Self::Large => 16.0,
            Self::Small => 12.0,
            Self::Medium => 14.0,
            Self::XSmall => 10.0,
        }
    }
}

use aa_theme_iced::Theme as AppTheme;
use iced::widget::text;
use iced::{Color, Element, Font};
use std::sync::OnceLock;

/// 同名自由函数：默认文字标签（等价于 `Label::new(text).into_element(theme)`）。
pub fn label<'a, Message: Clone + 'a>(
    text: impl Into<String>,
    theme: &'a AppTheme,
) -> Element<'a, Message> {
    Label::new(text).into_element(theme)
}

/// 文字标签 —— 对应 Zed `ui::Label`。
pub struct Label {
    text: String,
    size: LabelSize,
    color: Option<Color>,
    buffer_font: bool,
    center_text: bool,
}

impl Label {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: LabelSize::default(),
            color: None,
            buffer_font: false,
            center_text: false,
        }
    }

    pub fn size(mut self, size: LabelSize) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// 用编辑器字体（对应 Zed `.buffer_font(cx)`）。
    pub fn buffer_font(mut self) -> Self {
        self.buffer_font = true;
        self
    }

    /// 文本逐行水平居中（对应 Zed gpui 的 `.text_center()`）。
    pub fn center_text(mut self) -> Self {
        self.center_text = true;
        self
    }

    pub fn into_element<'a, Message: Clone + 'a>(
        self,
        theme: &'a AppTheme,
    ) -> Element<'a, Message> {
        let colors = theme.colors();
        let mut label = text(self.text)
            .size(self.size.pixels())
            .color(self.color.unwrap_or(colors.text));
        if self.center_text {
            label = label.align_x(iced::alignment::Horizontal::Center);
        }
        if self.buffer_font {
            label = label.font(buffer_font());
        }
        label.into()
    }
}


/// 编辑器字体（Zed `buffer_font`）。由宿主注册一次；未注册时回退默认字体。
static BUFFER_FONT: OnceLock<Font> = OnceLock::new();

pub fn set_buffer_font(font: Font) {
    let _ = BUFFER_FONT.set(font);
}

pub fn buffer_font() -> Font {
    *BUFFER_FONT.get().unwrap_or(&Font::DEFAULT)
}
