//! 图标组件 —— 对应 Zed 的 `ui::Icon`。
//!
//! 图形来自 [`aa_icons`]（与 gpui 侧同一套 SVG），着色跟随主题的文本色令牌。
//! iced 没有资产源，字节经 [`aa_icons::IconName::svg_bytes`] 编译期内嵌。
//!
//! ## 渲染：2× 超采样（gpui `SMOOTH_SVG_SCALE_FACTOR` 同款）
//!
//! iced 的 svg widget 把 SVG 按目标尺寸 **1×** 光栅化（resvg）直接上屏：16
//! 网格图标渲染到非 4 倍数尺寸（14px、10px）时，网格坐标 ×缩放比会落到
//! 像素**边界**上，抗锯齿把线条摊成两个半亮像素——app menu ☰ 在 Small(14px)
//! 下中间那条发暗就是实例（用户对照 Zed 发现）。gpui 不受影响：
//! `gpui/src/svg_renderer.rs` 的 `SMOOTH_SVG_SCALE_FACTOR = 2.` 把 SVG 先按
//! 2 倍尺寸光栅化再缩回，笔画覆盖的光栅行 ≥2 行，相位差被降采样抹平。
//!
//! 本组件走同一思路：[`aa_icons::IconName::rasterize_svg`] 以**显示边长 × 2**
//! 光栅化成 RGBA 纹理（RGB 染成主题文本色、保留 alpha），再用 image widget
//! 显示——hidpi 下纹理与物理像素 1:1，1x 屏 2:1 降采样，两种场景都清晰。
//! 光栅结果按（图标, 尺寸, 颜色）缓存：视图每帧重建，光标悬停变色会产生
//! 新 key，旧条目保留（量很小）。

use aa_icons::IconName;
use aa_theme_iced::Theme as AppTheme;
use iced::widget::image;
use iced::{Element, Length};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// 图标尺寸 —— 与 zed `ui::IconSize` 同名同值。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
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

/// 一个图标（2× 超采样光栅化，着色跟随主题的文本色令牌）。
pub struct Icon {
    icon: IconName,
    size: IconSize,
    /// 染色（Zed `Icon::color`）；None 用主题 text 色。
    color: Option<iced::Color>,
}

impl Icon {
    /// 新建一个图标。
    pub fn new(icon: IconName) -> Self {
        Self {
            icon,
            size: IconSize::default(),
            color: None,
        }
    }

    /// 指定尺寸。
    pub fn size(mut self, size: IconSize) -> Self {
        self.size = size;
        self
    }

    /// 指定图标颜色（对应 Zed `Icon::color`）。
    pub fn color(mut self, color: iced::Color) -> Self {
        self.color = Some(color);
        self
    }

    /// 渲染成元素；`theme` 用于取文本色令牌（= 上游 `Color::Default`）。
    pub fn into_element<'a, Message: Clone + 'a>(
        self,
        theme: &'a AppTheme,
    ) -> Element<'a, Message> {
        let colors = theme.colors();
        let color = self.color.unwrap_or(colors.text);
        iced::widget::image::Image::new(image_handle(self.icon, self.size, color))
            .width(Length::Fixed(self.size.pixels()))
            .height(Length::Fixed(self.size.pixels()))
            .into()
    }
}

/// (图标, 尺寸, 染色 RGB, alpha) → 2× 超采样纹理的缓存。
static IMAGE_CACHE: OnceLock<Mutex<HashMap<(IconName, IconSize, [u8; 3], u8), image::Handle>>> =
    OnceLock::new();

/// 图标的 image handle：按「显示边长 × 2」光栅化（gpui
/// `SMOOTH_SVG_SCALE_FACTOR` 同款超采样），RGB 染成 `color`，并把 `color.a`
/// 乘进光栅结果的 alpha —— 和 gpui `Icon::color(Color::Muted.opacity(0.5))`
/// 一样是真正的透明度，不是用底色混出的假暗色。
pub fn image_handle(icon: IconName, size: IconSize, color: iced::Color) -> image::Handle {
    let color_rgb: [u8; 3] = [
        (color.r * 255.0) as u8,
        (color.g * 255.0) as u8,
        (color.b * 255.0) as u8,
    ];
    let alpha = (color.a * 255.0).round() as u8;
    let cache = IMAGE_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    cache
        .lock()
        .expect("图标缓存锁")
        .entry((icon, size, color_rgb, alpha))
        .or_insert_with(|| {
            let raster_px = (size.pixels() * 2.0) as u32;
            let (w, h, mut bytes) = icon
                .rasterize_svg(
                    icon.svg_bytes().expect("图标未随 aa_icons 内嵌"),
                    raster_px,
                    color_rgb,
                )
                .expect("图标光栅化失败");
            // rasterize_svg 输出非预乘 RGBA：只缩放 alpha 通道。
            for pixel in bytes.chunks_exact_mut(4) {
                pixel[3] = ((pixel[3] as u16 * alpha as u16) / 255) as u8;
            }
            image::Handle::from_rgba(w, h, bytes)
        })
        .clone()
}
