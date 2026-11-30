//! 图标名枚举 —— 变体清单由 `build.rs` 扫描 `assets/icons/` 自动生成
//! （gpui-kit 同款做法：SVG 文件名是唯一事实源，加图标 = 放文件重编译）。
//!
//! strum/serde 的 derive 在生成代码里原样保留：`IntoEnumIterator`（aa_ui_zed
//! 的图标全集展示页）、`EnumString`（资产目录反解析）、`IntoStaticStr` 都有
//! 消费者，不能丢。序列化行为也不变（默认按变体名 PascalCase 输出）。

include!(concat!(env!("OUT_DIR"), "/icon_name.rs"));

impl IconName {
    /// 返回内嵌在本 crate 里的 SVG 字节。
    ///
    /// gpui 侧走应用自己的 AssetSource 运行时加载（`aa_assets_core` 的
    /// RustEmbed 已经把整套图标嵌进去了）；iced 侧没有资产源可用，只能吃
    /// 编译期内嵌的字节。只有窗口控制的四枚走内嵌 —— iced 侧目前也只有它们
    /// 用得到，不把整套 298 个 SVG 再嵌一遍占二进制体积。
    /// 把 SVG 光栅化为 RGBA（直线、非预乘），供 image widget 显示。
    ///
    /// `size_px` 是**光栅边长**——调用方按 gpui `SMOOTH_SVG_SCALE_FACTOR` 的
    /// 思路传「显示边长 × 2」（2× 超采样）：hidpi 下纹理与物理像素 1:1，
    /// 1x 屏 2:1 降采样，两种场景都清晰。`color` 为染色 RGB——保留光栅
    /// alpha、整体替换 RGB（与 iced svg 的 `color` 过滤器同一效果）。
    ///
    /// 为什么 iced 侧需要它：iced 的 svg widget 按 1× 光栅化直接上屏，16
    /// 网格图标渲染到非 4 倍数尺寸（14px/10px）时网格坐标落像素边界，
    /// 抗锯齿把线条摊成半亮像素（app menu ☰ 中间线发暗的根因）；gpui 靠
    /// 2× 超采样抹平了这一点。光栅化每帧做会烧 CPU，调用方须按
    /// （图标, 尺寸, 颜色）缓存结果。
    pub fn rasterize_svg(
        self,
        bytes: &[u8],
        size_px: u32,
        color: [u8; 3],
    ) -> Option<(u32, u32, Vec<u8>)> {
        let options = resvg::usvg::Options::default();
        let tree = resvg::usvg::Tree::from_data(bytes, &options).ok()?;
        let svg_size = tree.size();
        let scale = size_px as f32 / svg_size.width().max(svg_size.height());

        let mut pixmap = resvg::tiny_skia::Pixmap::new(size_px, size_px)?;
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(scale, scale),
            &mut pixmap.as_mut(),
        );

        // 染色：tiny_skia 的数据是预乘 RGBA——预乘的 RGB 丢弃（只取 alpha），
        // 非预乘输出 rgb = 染色、alpha = 光栅结果。
        let data = pixmap.take();
        let mut rgba = Vec::with_capacity(data.len());
        for premul in data.chunks_exact(4) {
            rgba.extend_from_slice(&[color[0], color[1], color[2], premul[3]]);
        }
        Some((size_px, size_px, rgba))
    }

    pub fn svg_bytes(self) -> Option<&'static [u8]> {
        match self {
            IconName::GenericMinimize => Some(include_bytes!(
                "../../../../assets/icons/generic_minimize.svg"
            )),
            IconName::GenericMaximize => Some(include_bytes!(
                "../../../../assets/icons/generic_maximize.svg"
            )),
            IconName::GenericRestore => Some(include_bytes!(
                "../../../../assets/icons/generic_restore.svg"
            )),
            IconName::GenericClose => {
                Some(include_bytes!("../../../../assets/icons/generic_close.svg"))
            }
            IconName::Close => Some(include_bytes!("../../../../assets/icons/close.svg")),
            IconName::Folder => Some(include_bytes!("../../../../assets/icons/folder.svg")),
            IconName::Menu => Some(include_bytes!("../../../../assets/icons/menu.svg")),
            IconName::ChevronDown => {
                Some(include_bytes!("../../../../assets/icons/chevron_down.svg"))
            }
            // picker 触发器（Zed `render_picker_trigger_button` 的 ChevronUpDown）。
            IconName::ChevronUpDown => {
                Some(include_bytes!("../../../../assets/icons/chevron_up_down.svg"))
            }
            IconName::GitBranch => Some(include_bytes!("../../../../assets/icons/git_branch.svg")),
            IconName::MagnifyingGlass => Some(include_bytes!(
                "../../../../assets/icons/magnifying_glass.svg"
            )),
            IconName::FolderAdd => Some(include_bytes!("../../../../assets/icons/folder_add.svg")),
            // Zed Project Panel 按钮用的图标（project_panel.rs:8302 / tooltip "Project Panel"）。
            IconName::FileTree => Some(include_bytes!("../../../../assets/icons/file_tree.svg")),
            // 正负号（上加号/下减号）图标，用作 Changes Panel 按钮。
            IconName::Diff => Some(include_bytes!("../../../../assets/icons/diff.svg")),
            IconName::Settings => Some(include_bytes!("../../../../assets/icons/settings.svg")),
            IconName::ChevronRight => {
                Some(include_bytes!("../../../../assets/icons/chevron_right.svg"))
            }
            IconName::Copy => Some(include_bytes!("../../../../assets/icons/copy.svg")),
            IconName::XCircle => Some(include_bytes!("../../../../assets/icons/x_circle.svg")),
            IconName::AtSign => Some(include_bytes!("../../../../assets/icons/at_sign.svg")),
            IconName::Plus => Some(include_bytes!("../../../../assets/icons/plus.svg")),
            IconName::Crosshair => Some(include_bytes!("../../../../assets/icons/crosshair.svg")),
            IconName::Maximize => Some(include_bytes!("../../../../assets/icons/maximize.svg")),
            IconName::Minimize => Some(include_bytes!("../../../../assets/icons/minimize.svg")),
            IconName::Send => Some(include_bytes!("../../../../assets/icons/send.svg")),
            IconName::QueueMessage => {
                Some(include_bytes!("../../../../assets/icons/queue_message.svg"))
            }
            IconName::File => Some(include_bytes!("../../../../assets/icons/file.svg")),
            IconName::Code => Some(include_bytes!("../../../../assets/icons/code.svg")),
            IconName::Thread => Some(include_bytes!("../../../../assets/icons/thread.svg")),
            IconName::Image => Some(include_bytes!("../../../../assets/icons/image.svg")),
            IconName::CursorIBeam => {
                Some(include_bytes!("../../../../assets/icons/cursor_i_beam.svg"))
            }
            // 侧栏项目头的 + / ··· 按钮（对应 Zed project header）。
            IconName::Plus => Some(include_bytes!("../../../../assets/icons/plus.svg")),
            IconName::Crosshair => Some(include_bytes!("../../../../assets/icons/crosshair.svg")),
            IconName::Maximize => Some(include_bytes!("../../../../assets/icons/maximize.svg")),
            IconName::Minimize => Some(include_bytes!("../../../../assets/icons/minimize.svg")),
            IconName::Ellipsis => Some(include_bytes!("../../../../assets/icons/ellipsis.svg")),
            // 侧边栏切换（标题栏按钮）：展开态 = 面板里带线程列表，收起态 = 空面板。
            IconName::ThreadsSidebarLeftOpen => Some(include_bytes!(
                "../../../../assets/icons/threads_sidebar_left_open.svg"
            )),
            IconName::ThreadsSidebarLeftClosed => Some(include_bytes!(
                "../../../../assets/icons/threads_sidebar_left_closed.svg"
            )),
            IconName::ThreadsSidebarRightOpen => Some(include_bytes!(
                "../../../../assets/icons/threads_sidebar_right_open.svg"
            )),
            IconName::ThreadsSidebarRightClosed => Some(include_bytes!(
                "../../../../assets/icons/threads_sidebar_right_closed.svg"
            )),
            // 环境机器 / agent 图标（线程行第二行用；与 t3code 的
            // EnvironmentMachineIcon / provider icon 同款语义）。
            IconName::MachineServer => Some(include_bytes!(
                "../../../../assets/icons/machine_server.svg"
            )),
            IconName::MachineCloud => {
                Some(include_bytes!("../../../../assets/icons/machine_cloud.svg"))
            }
            IconName::MachineDesktop => Some(include_bytes!(
                "../../../../assets/icons/machine_desktop.svg"
            )),
            IconName::MachineLaptop => Some(include_bytes!(
                "../../../../assets/icons/machine_laptop.svg"
            )),
            IconName::MachineMacMini => Some(include_bytes!(
                "../../../../assets/icons/machine_mac_mini.svg"
            )),
            IconName::MachineMacStudio => Some(include_bytes!(
                "../../../../assets/icons/machine_mac_studio.svg"
            )),
            IconName::Linux => Some(include_bytes!("../../../../assets/icons/linux.svg")),
            IconName::AiZed => Some(include_bytes!("../../../../assets/icons/ai_zed.svg")),
            IconName::AiOpenCode => {
                Some(include_bytes!("../../../../assets/icons/ai_open_code.svg"))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use strum::{IntoEnumIterator as _, ParseError};

    use crate::IconName;

    /// 资产根：`CARGO_MANIFEST_DIR`（`packages/ui/icons`）上跳三层到仓库根。
    fn asset_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../assets")
    }

    /// 双向保障之一：每个枚举变体都有对应的 SVG 文件（`path()` 生成的路径
    /// 一定能命中真实文件）。
    #[test]
    fn test_all_icons_exist() {
        for icon in IconName::iter() {
            let icon_path = asset_path().join(&*icon.path());
            assert!(
                icon_path.exists(),
                "Icon {icon:?} does not exist at {icon_path:?}",
            );
        }
    }

    /// 双向保障之二：资产目录里出现的每个 SVG 文件名都能解析回枚举 ——
    /// 防止放了文件却忘了建变体。
    #[test]
    fn test_no_dangling_icons() -> Result<(), ParseError> {
        let icons_dir = asset_path().join("icons");

        for entry in std::fs::read_dir(&icons_dir).expect("failed to read icons directory") {
            let path = entry.expect("failed to read icons directory entry").path();
            if path.extension().is_none_or(|extension| extension != "svg") {
                continue;
            }
            let file_stem = path
                .file_stem()
                .and_then(|file_stem| file_stem.to_str())
                .expect("icon file name is not valid UTF-8");

            file_stem.parse::<IconName>()?;
        }

        Ok(())
    }
}
