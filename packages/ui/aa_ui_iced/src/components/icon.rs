//! 图标组件 —— 对应 Zed 的 `ui::Icon`。
//!
//! 图形来自 [`aa_icons`]（与 gpui 侧同一套 SVG），着色跟随主题的文本色令牌。
//! iced 没有资产源，字节经 [`aa_icons::IconName::svg_bytes`] 编译期内嵌。
//!
//! ## 已知渲染差异：半像素采样（待通用化，见 [`icon_handle`]）
//!
//! iced 的 svg widget 把 SVG 按目标尺寸 **1×** 光栅化（resvg），没有超采样。
//! 图标按 16 网格创作、目标尺寸是「非 4 的倍数」（14px、10px）时，网格坐标
//! ×缩放比会落到像素**边界**上：抗锯齿把那条线摊成两个半亮像素，而同组里
//! 落在像素中心的线是全亮的——看起来就是「某一条发暗」。实例：menu.svg 的
//! 三条线（y=4/8/12）在 Small(14px) 下 = 3.5 / 7.0 / 10.5，中间那条暗了
//! （用户对照 Zed 发现）。
//!
//! 上游 gpui 不受影响：`gpui/src/svg_renderer.rs` 有
//! `SMOOTH_SVG_SCALE_FACTOR = 2.` —— SVG **先按 2 倍尺寸光栅化再缩回**，
//! 笔画覆盖的光栅行 ≥2 行，降采样把相位差抹平（14px → 28px 光栅，三条线
//! 在最终帧都是全亮）。
//!
//! **方向**：目前只对报告过的 `Menu`@Small 做了 viewBox 平移特例（像素格
//! 对齐的解法，见 [`icon_handle`]）；等 iced 侧图标消费方变多、出现新的
//! 尺寸坑时，把它通用化成「svg 渲染统一 2× 超采样」（gpui 同款解法）。

use aa_icons::IconName;
use aa_theme_iced::Theme as AppTheme;
use iced::widget::svg;
use iced::{Element, Length};

/// 图标尺寸 —— 与 zed `ui::IconSize` 同名同值。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconSize {
    /// 10px
    Indicator,
    /// 12px
    XSmall,
    /// 14px
    Small,
    /// 16px（默认）
    #[default]
    Medium,
    /// 48px
    XLarge,
}

impl IconSize {
    /// 图标的像素边长。
    pub fn pixels(self) -> f32 {
        match self {
            Self::Indicator => 10.0,
            Self::XSmall => 12.0,
            Self::Small => 14.0,
            Self::Medium => 16.0,
            Self::XLarge => 48.0,
        }
    }
}

/// 一个图标（SVG，着色跟随文本色令牌）。
///
/// 与上游同款构建方式：`Icon::new(IconName::Menu).size(IconSize::Small)`，
/// 渲染时递入主题取色。
pub struct Icon {
    icon: IconName,
    size: IconSize,
}

impl Icon {
    /// 新建一个图标。
    pub fn new(icon: IconName) -> Self {
        Self {
            icon,
            size: IconSize::default(),
        }
    }

    /// 指定尺寸。
    pub fn size(mut self, size: IconSize) -> Self {
        self.size = size;
        self
    }

    /// 渲染成元素；`theme` 用于取文本色令牌。
    ///
    /// 上游的图标色走 `Color::Default`（= 文本色），这里同一来源；svg 的
    /// `color` 过滤器保 alpha 换 RGB，SVG 里写死的笔画色会被整体替换。
    pub fn into_element<'a, Message: Clone + 'a>(
        self,
        theme: &'a AppTheme,
    ) -> Element<'a, Message> {
        let colors = theme.colors();
        svg::Svg::new(icon_handle(self.icon, self.size))
            .width(Length::Fixed(self.size.pixels()))
            .height(Length::Fixed(self.size.pixels()))
            .style(move |_, _| svg::Style {
                color: Some(colors.text),
            })
            .into()
    }
}

/// 图标的渲染字节，按（图标, 尺寸）做必要的预处理。
///
/// 目前只有一条特例：**☰（`Menu`）在 Small(14px)**。menu.svg 是 16 网格，
/// 直接缩到 14px（×0.875）时三条线（y = 4/8/12）落在 3.5 / 7.0 / 10.5 ——
/// 中间那条正好压在像素**边界**上，resvg 的抗锯齿把它摊成两个半亮像素，
/// 上下两条各占一个全亮像素（用户看到的「中间那条暗了」）。修法：viewBox
/// 平移 0.5、按 1:1 渲染（`viewBox="0.5 0.5 14 14" width=14 height=14`），
/// 三条线全部落到像素**中心**（3.5 / 7.5 / 11.5）—— 一样粗、一样亮，盒子
/// 仍是 14px，字形保持 1:1 比例。结果缓存（每帧重建视图，别重复拼字符串）。
pub(super) fn icon_handle(icon: IconName, size: IconSize) -> svg::Handle {
    static MENU_SMALL: std::sync::OnceLock<svg::Handle> = std::sync::OnceLock::new();
    if icon == IconName::Menu && size == IconSize::Small {
        return MENU_SMALL
            .get_or_init(|| {
                let source =
                    std::str::from_utf8(icon.svg_bytes().expect("菜单图标未随 aa_icons 内嵌"))
                        .expect("SVG 是 UTF-8");
                let patched = source
                    .replace(
                        "width=\"16\" height=\"16\"",
                        "width=\"14\" height=\"14\" viewBox=\"0.5 0.5 14 14\"",
                    )
                    .into_bytes();
                assert_ne!(
                    source.as_bytes(),
                    patched,
                    "menu.svg 的形状变了，上面的 viewBox 平移要跟着改"
                );
                svg::Handle::from_memory(std::borrow::Cow::Owned(patched))
            })
            .clone();
    }
    svg::Handle::from_memory(icon.svg_bytes().expect("图标未随 aa_icons 内嵌"))
}
