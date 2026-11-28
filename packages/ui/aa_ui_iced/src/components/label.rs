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
    /// 10px
    XSmall,
}

impl LabelSize {
    /// 文字的像素字号。
    pub fn pixels(self) -> f32 {
        match self {
            Self::Large => 16.0,
            Self::Small => 12.0,
            Self::XSmall => 10.0,
        }
    }
}
