//! 标题栏的「窗口框架」部分 —— 对应 Zed 的 `crates/platform_title_bar`。
//!
//! Zed 把这个 crate 分成两块：
//!
//! - [`PlatformTitleBar`](https://github.com/zed-industries/zed)：窗口框架本身 ——
//!   高度、底色（失焦变暗）、`WindowControlArea::Drag` 拖拽区、最小化/最大化/关闭
//!   按钮的摆位。按钮本身在 `platforms/{linux,windows}.rs` 里。
//! - `crates/title_bar`：标题栏**内容**（File/Edit/… 菜单、项目名、分支、协作者、
//!   用户菜单）。那是各应用自己拼的，不属于本组件。
//!
//! 本文件是前者的 iced 版：一条可拖拽的横条 + 两端的插槽（`left` / `right`）+ 窗口
//! 按钮。内容由宿主（aa_term 的 `title_bar` crate）填。
//!
//! **需要配合窗口设置**：iced 默认让窗口管理器画装饰（SSD），那就别用本组件；要让
//! 它有用，宿主得 `window::Settings { decorations: false, .. }` —— 也就是 CSD。
//! iced 拿不到「当前是 SSD 还是 CSD」（zed 用 `window.window_decorations()`），所以
//! 画不画窗口按钮由宿主决定（[`TitleBar::window_controls`]）。
//!
//! **未搬**：
//!
//! - **圆角与 CSD 边框**（zed：`CLIENT_SIDE_DECORATION_ROUNDING` 10px + 1px 边框，
//!   配合透明窗口）。iced 要圆角就得开 `transparent`，那要求合成器；裸 X11（无合成
//!   器）下会变成黑角，所以先不做。
//! - **按窗口管理器布局摆按钮**：已搬一半 —— [`WindowButtonLayout::parse`] 与
//!   上游 `WindowButtonLayout::parse` 同一套 GNOME 语法，[`WindowButtonLayout::read_from_system`]
//!   启动时读一次 KDE 的 `kwinrc` / GNOME 的 gsetting（iced/winit 没有上游那条
//!   xdg-desktop-portal 管道）。**没搬的是实时变化订阅**（上游改系统设置立刻
//!   跟着变，iced 侧要重启应用）。
//! - **最大化/还原图标切换**（zed 的 `Restore` 变体）：要 `window::is_maximized`
//!   异步查一次、再订阅变化，先不做，固定画最大化图标。
//! - 系统窗口标签页（`system_window_tabs.rs`）、Mac 红绿灯（`TRAFFIC_LIGHT_PADDING`）、
//!   双击标题栏最大化（zed 只有 Mac 与 Linux 有，iced 侧等真有需求再说）。
//! - 按 `WindowControls` 能力过滤（上游对 minimize/maximize 还要看窗口支持）。

use super::icon::{IconSize, image_handle};
use aa_theme_iced::Theme as AppTheme;
use iced::widget::{Row, button, container, image, mouse_area, row, space};
use iced::{Alignment, Background, Border, Element, Fill, Length, Padding};

/// 标题栏的最小高度（zed `platform_title_bar_height` 的下限）。
pub const TITLE_BAR_MIN_HEIGHT: f32 = 34.0;

/// 窗口按钮的边长（zed `LinuxWindowControls` 的 `w_5()`/`h_5()`，20px）。
///
/// 上游 Linux 的窗口按钮是 20×20 的圆形悬停块，不是 Windows 版那种
/// 36px 宽、占满标题栏高的整条 —— iced 版此前抄的是 Windows 规格，与
/// 同机跑的 Zed/aa-zed 观感对不上，现已统一到 Linux 规格。
pub const CAPTION_BUTTON_WIDTH: f32 = 20.0;

/// 窗口按钮里图标的边长（aa-zed 侧 `svg().size_4()`，即 16px）。
pub const CAPTION_ICON_SIZE: f32 = 16.0;

/// 按钮组内的间距（zed `LinuxWindowControls` 的 `gap_3()`，12px）。
pub const CAPTION_GROUP_SPACING: f32 = 12.0;

/// 按钮组两侧的内边距（zed `LinuxWindowControls` 的 `px_3()`，12px）。
pub const CAPTION_GROUP_PADDING: f32 = 12.0;

/// 左侧内容的内边距（zed 标题栏的 `pl_2()`）—— 有左按钮组时被组内
/// `px_3()` 取代（归零）。
pub const TITLE_BAR_LEFT_PADDING: f32 = 8.0;

/// 右组成员之间的间距（zed 右组的 `gap_1()`，4px）。
pub const RIGHT_SLOT_SPACING: f32 = 4.0;

/// 右组的右缘内边距（zed 右组的 `pr_1()`，4px）。
pub const RIGHT_SLOT_PADDING: f32 = 4.0;

/// **主动审美修改**：右侧窗口按钮组与相邻按钮之间的组内边距。
/// Zed 是组内 `px_3`(12) + 右槽 `pr_1`(4) = 16px；这里改成 8 + 4 = **12px**。
/// 只调靠内容那一侧，贴窗口边缘仍是 12px。
pub const RIGHT_CONTROLS_INNER_PADDING: f32 = 8.0;

/// 平台标题栏高度。
///
/// 与 zed 的 `platform_title_bar_height` 同公式：`1.75 × rem`，下限 34px（Windows
/// 上上游固定 32，这里不做平台分支 —— 只有一条 Linux 路径）。
///
/// iced 没有 gpui 的 `window.rem_size()`，拿界面的基准字号（iced 默认 16px）当 rem：
/// `text_size` 就传它。
pub fn platform_title_bar_height(text_size: f32) -> f32 {
    (1.75 * text_size).max(TITLE_BAR_MIN_HEIGHT)
}

/// 窗口按钮。对应 zed 的 `WindowsCaptionButton`（少了 `Restore`，见模块头）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowControl {
    /// 最小化。
    Minimize,
    /// 最大化。
    Maximize,
    /// 关闭。
    Close,
}

impl WindowControl {
    /// 按钮上的图标 —— aa-zed 侧 `WindowControlType::icon()` 的同款
    /// （`aa_icons` 的 `Generic*` SVG，上游是 Segoe MDL2 图标字体，Linux 上没有）。
    pub fn icon(self) -> aa_icons::IconName {
        match self {
            WindowControl::Minimize => aa_icons::IconName::GenericMinimize,
            WindowControl::Maximize => aa_icons::IconName::GenericMaximize,
            WindowControl::Close => aa_icons::IconName::GenericClose,
        }
    }

    /// 稳定的控件 id：测试按 id 定位/点击（iced 的 `button` 不收 id，
    /// 由 [`caption_button`] 外面套的容器挂上）。
    pub fn id(self) -> iced::widget::Id {
        iced::widget::Id::new(match self {
            WindowControl::Minimize => "window-control-minimize",
            WindowControl::Maximize => "window-control-maximize",
            WindowControl::Close => "window-control-close",
        })
    }
}

/// 每侧最多放几个窗口按钮（上游 `gpui::MAX_BUTTONS_PER_SIDE` 同值）。
pub const MAX_BUTTONS_PER_SIDE: usize = 3;

/// 窗口按钮的布局：左/右各一组。与上游 `gpui::WindowButtonLayout` 同构
/// （那边枚举叫 `WindowButton`，这里复用 [`WindowControl`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowButtonLayout {
    /// 标题栏左侧的按钮（按显示顺序）。
    pub left: [Option<WindowControl>; MAX_BUTTONS_PER_SIDE],
    /// 标题栏右侧的按钮（按显示顺序）。
    pub right: [Option<WindowControl>; MAX_BUTTONS_PER_SIDE],
}

impl WindowButtonLayout {
    /// Zed 的 Linux 兜底布局：全部在右，顺序为最小化、最大化、关闭
    /// （上游 `WindowButtonLayout::linux_default`）。
    pub fn linux_default() -> Self {
        Self {
            left: [None; MAX_BUTTONS_PER_SIDE],
            right: [
                Some(WindowControl::Minimize),
                Some(WindowControl::Maximize),
                Some(WindowControl::Close),
            ],
        }
    }

    /// 解析 GNOME 语法的 `button-layout` 字符串（如 `"close,minimize:maximize"`，
    /// 冒号左侧是标题栏左边、右侧是右边；只认三个键名，未识别的忽略；同一键
    /// 重复只收第一次；每侧最多 [`MAX_BUTTONS_PER_SIDE`] 个）。与上游
    /// `gpui::WindowButtonLayout::parse` 同一套规则。
    pub fn parse(layout_string: &str) -> Result<Self, String> {
        fn parse_side(
            side: &str,
            seen: &mut [bool; MAX_BUTTONS_PER_SIDE],
        ) -> [Option<WindowControl>; MAX_BUTTONS_PER_SIDE] {
            let mut result = [None; MAX_BUTTONS_PER_SIDE];
            let mut slot = 0;
            for name in side.split(',') {
                let name = name.trim();
                let button = match name {
                    "minimize" => WindowControl::Minimize,
                    "maximize" => WindowControl::Maximize,
                    "close" => WindowControl::Close,
                    _ => continue,
                };
                if seen[button as usize] {
                    continue;
                }
                if let Some(cell) = result.get_mut(slot) {
                    *cell = Some(button);
                    seen[button as usize] = true;
                    slot += 1;
                }
            }
            result
        }

        let (left, right) = layout_string.split_once(':').unwrap_or(("", layout_string));
        let mut seen = [false; MAX_BUTTONS_PER_SIDE];
        let layout = Self {
            left: parse_side(left, &mut seen),
            right: parse_side(right, &mut seen),
        };
        if layout.left.iter().all(Option::is_none) && layout.right.iter().all(Option::is_none) {
            return Err(format!("button layout {layout_string:?} 没有可识别的按钮"));
        }
        Ok(layout)
    }

    /// KDE（KWin）的按钮字母码 → 窗口控制：`I`=最小化、`A`=最大化、`X`=关闭，
    /// 其余（菜单 `M`、帮助 `H`……）不是这三键，忽略。最多收前三个。
    fn parse_kde_buttons(value: &str) -> [Option<WindowControl>; MAX_BUTTONS_PER_SIDE] {
        let mut result = [None; MAX_BUTTONS_PER_SIDE];
        let mut slot = 0;
        for letter in value.trim().trim_matches('"').chars() {
            let button = match letter {
                'I' => WindowControl::Minimize,
                'A' => WindowControl::Maximize,
                'X' => WindowControl::Close,
                _ => continue,
            };
            if let Some(cell) = result.get_mut(slot) {
                *cell = Some(button);
                slot += 1;
            }
            if slot == MAX_BUTTONS_PER_SIDE {
                break;
            }
        }
        result
    }

    /// 读一次系统的窗口按钮布局。
    ///
    /// 上游走 xdg-desktop-portal 读 GNOME 的 gsetting 并订阅变化；iced 侧没有
    /// 这条管道，只能启动时读一次桌面配置，改系统布局后要重启应用：
    ///
    /// 1. KDE（KWin）：`~/.config/kwinrc` 的 `[org.kde.kdecoration2]`
    ///    `ButtonsOnLeft` / `ButtonsOnRight`（字母码见 [`Self::parse_kde_buttons`]）；
    /// 2. GNOME 及对齐 gsettings 的桌面：`org.gnome.desktop.wm.preferences`
    ///    `button-layout`，走 `gsettings` 命令行（GNOME 语法，见 [`Self::parse`]）；
    /// 3. 都读不到 → [`Self::linux_default`]（全在右）。
    pub fn read_from_system() -> Self {
        if let Some(layout) = Self::read_kwin_layout() {
            return layout;
        }
        if let Some(layout) = Self::read_gnome_layout() {
            return layout;
        }
        Self::linux_default()
    }

    /// 读 `~/.config/kwinrc`。组与两个键都在才算读到（KDE 未自定义按钮时
    /// 通常没有这个组，落到下一个来源 —— 其默认布局恰与 `linux_default` 一致）。
    fn read_kwin_layout() -> Option<Self> {
        let home = std::env::var("HOME").ok()?;
        let content = std::fs::read_to_string(format!("{home}/.config/kwinrc")).ok()?;
        // 最小 INI 解析：只认 [org.kde.kdecoration2] 组里的两个键。
        let mut section = String::new();
        let mut left = None;
        let mut right = None;
        for line in content.lines() {
            let line = line.trim();
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].to_owned();
            } else if section == "org.kde.kdecoration2" {
                if let Some(value) = line.strip_prefix("ButtonsOnLeft=") {
                    left = Some(Self::parse_kde_buttons(value));
                }
                if let Some(value) = line.strip_prefix("ButtonsOnRight=") {
                    right = Some(Self::parse_kde_buttons(value));
                }
            }
        }
        Some(Self {
            left: left?,
            right: right?,
        })
    }

    /// 读 GNOME 侧的 gsetting（走 `gsettings` 命令行，一次子进程开销）。
    fn read_gnome_layout() -> Option<Self> {
        let output = std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.wm.preferences", "button-layout"])
            .output()
            .ok()?;
        let layout = String::from_utf8(output.stdout).ok()?;
        let layout = layout.trim().trim_matches('\'').trim_matches('"');
        Self::parse(layout).ok()
    }
}

/// 标题栏（窗口框架）。
///
/// 用法：宿主填两端的插槽，把「按下整条 = 拖窗口」与三个窗口按钮的消息接上，
/// 再自己决定窗口按钮要不要画。
///
/// ```ignore
/// TitleBar::new(&theme)
///     .focused(self.focused)
///     .text_size(16.)
///     .left(menu_bar)
///     .right(status_items)
///     .window_controls(true)
///     .on_drag(Message::DragWindow)
///     .on_window_control(Message::WindowControl)
///     .into_element()
/// ```
pub struct TitleBar<'a, Message> {
    theme: &'a AppTheme,
    focused: bool,
    text_size: f32,
    height: Option<f32>,
    window_controls: bool,
    /// 侧边栏打开时隐藏对应侧的窗口按钮 —— Zed 由 sidebar header 接管那一侧。
    hide_left_controls: bool,
    hide_right_controls: bool,
    /// 全屏时窗口按钮整体不渲染（上游 `PlatformTitleBar::render` 同款：
    /// `is_fullscreen() || is_simple_fullscreen()` 时左右组都不画）。
    fullscreen: bool,
    button_layout: Option<WindowButtonLayout>,
    left: Vec<Element<'a, Message>>,
    /// 居中内容（Zed 设置窗口标题栏的窗口标题）。
    center: Vec<Element<'a, Message>>,
    right: Vec<Element<'a, Message>>,
    on_drag: Option<Message>,
    /// 双击标题栏空白处（Zed Linux: `zoom_window()` 切换最大化）。
    on_double_click: Option<Message>,
    on_window_control: Option<Box<dyn Fn(WindowControl) -> Message + 'a>>,
}

impl<'a, Message> TitleBar<'a, Message> {
    /// 新建一条；`theme` 是取色用的主题。
    pub fn new(theme: &'a AppTheme) -> Self {
        TitleBar {
            theme,
            focused: true,
            text_size: 16.0,
            height: None,
            window_controls: false,
            hide_left_controls: false,
            hide_right_controls: false,
            fullscreen: false,
            button_layout: None,
            left: Vec::new(),
            center: Vec::new(),
            right: Vec::new(),
            on_drag: None,
            on_double_click: None,
            on_window_control: None,
        }
    }

    /// 窗口是否有焦点。
    ///
    /// 有影响是因为 Linux 上失焦的标题栏要变暗 —— 上游 `title_bar_color()` 在
    /// linux/freebsd 上这么分（`title_bar_background` / `title_bar_inactive_background`），
    /// 别的平台不分。
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// 基准字号，用来算高度（[`platform_title_bar_height`] 的入参）。
    pub fn text_size(mut self, text_size: f32) -> Self {
        self.text_size = text_size;
        self
    }

    /// 直接指定高度；不给就按 [`platform_title_bar_height`] 算。
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// 画不画最小化/最大化/关闭（只有 CSD 才该画，见模块头）。
    pub fn window_controls(mut self, window_controls: bool) -> Self {
        self.window_controls = window_controls;
        self
    }

    /// 隐藏某侧的窗口按钮（侧边栏打开、由 sidebar header 接管那一侧时用）。
    /// 与 Zed `show_left/right_controls = !(sidebar.open && side == ...)` 同款。
    pub fn hide_left_controls(mut self, hide: bool) -> Self {
        self.hide_left_controls = hide;
        self
    }

    pub fn hide_right_controls(mut self, hide: bool) -> Self {
        self.hide_right_controls = hide;
        self
    }

    /// 窗口按钮的布局（左/右各一组）。
    ///
    /// 不给则用 [`WindowButtonLayout::linux_default`]（全在右）。宿主可用
    /// [`WindowButtonLayout::read_from_system`] 跟随系统设置 —— 上游是 gpui
    /// 平台层读的（xdg-desktop-portal，带实时变化订阅），iced 侧由宿主显式
    /// 递进来，且只在启动时读一次。
    /// 是否处于全屏 —— 全屏时窗口按钮整体不渲染（上游同款：全屏没有
    /// 最小化/最大化/关闭的语义，按钮会盖住内容边缘）。
    pub fn fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    pub fn button_layout(mut self, layout: WindowButtonLayout) -> Self {
        self.button_layout = Some(layout);
        self
    }

    /// 加一条左侧内容（菜单、项目名、分支……）。
    pub fn left(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.left.push(content.into());
        self
    }

    /// 加一条右侧内容（协作者、状态、用户菜单……）。
    /// 居中内容（如窗口标题）。
    pub fn center(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.center.push(content.into());
        self
    }

    pub fn right(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.right.push(content.into());
        self
    }

    /// 按下标题栏空白处（不是按钮上）时产出的消息 —— 宿主拿它去
    /// `iced::window::drag(id)`。
    pub fn on_drag(mut self, message: Message) -> Self {
        self.on_drag = Some(message);
        self
    }

    /// 双击标题栏空白处时产出的消息 —— 宿主拿它去切换最大化
    /// （Zed Linux `window.zoom_window()`，`platform_title_bar.rs:283`）。
    pub fn on_double_click(mut self, message: Message) -> Self {
        self.on_double_click = Some(message);
        self
    }

    /// 窗口按钮的消息；不给就不画按钮（画了也点不动）。
    pub fn on_window_control(mut self, map: impl Fn(WindowControl) -> Message + 'a) -> Self {
        self.on_window_control = Some(Box::new(map));
        self
    }

    /// 拼出这条标题栏。
    pub fn into_element(self) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let colors = self.theme.colors();
        // 上游 `title_bar_color()`：linux 上失焦用木炭底，聚焦用主底色。
        let background = if self.focused {
            colors.title_bar_background
        } else {
            colors.title_bar_inactive_background
        };
        let height = self
            .height
            .unwrap_or_else(|| platform_title_bar_height(self.text_size));

        // 按钮布局决定标题栏两侧的空隙：上游在有左按钮组时**不**加 `pl_2()`
        // （组自身的 `px_3()` 提供间隙），右组缺席时靠内容的 `pr_1()`（4px）。
        let layout = self
            .button_layout
            .unwrap_or_else(WindowButtonLayout::linux_default);
        // 按钮组：组内间距与两侧内边距照 zed `LinuxWindowControls` 的
        // `gap_3()`/`px_3()`。左组在全部内容之前、右组在最后 —— 与上游
        // render 的左右摆位一致；某侧没配按钮就不画（`controls_group` 返回
        // None），用户把三键都挪去左边时右侧就是空的。
        // 全屏时左右按钮组整体不渲染 —— 内容 padding 的回退逻辑
        // （left 8 / right 4）随之自动生效，与上游 pl_2 的回退一致。
        let show_controls = self.window_controls && !self.fullscreen;
        let (left_controls, right_controls) =
            match (show_controls, self.on_window_control.as_deref()) {
                (true, Some(map)) => (
                    (!self.hide_left_controls).then(|| controls_group(self.theme, &layout.left, map)).flatten(),
                    // 主动审美修改：与右槽 4px 相加后间距 12px（Zed 原为 16px）。
                    (!self.hide_right_controls).then(|| {
                        controls_group_with_padding(
                            self.theme,
                            &layout.right,
                            map,
                            iced::Padding {
                                left: RIGHT_CONTROLS_INNER_PADDING,
                                ..iced::Padding::from([0.0, CAPTION_GROUP_PADDING])
                            },
                        )
                    }).flatten(),
                ),
                _ => (None, None),
            };
        let has_left_controls = left_controls.is_some();

        let mut content = row![]
            .height(Length::Fixed(height))
            .width(Fill)
            .align_y(Alignment::Center)
            .padding(Padding {
                top: 0.0,
                // 左：有按钮组时归零（组内 px_3 12px 顶上）；无则 8px（上游 pl_2）。
                left: if has_left_controls {
                    0.0
                } else {
                    TITLE_BAR_LEFT_PADDING
                },
                // 右：始终归零 —— Zed 的 PlatformTitleBar 外层没有右 padding；
                // 右缘的 4px 是右侧内容槽自己的 pr_1（见下方 right_slot），
                // 加上按钮组自身的 px_3 12px。之前这里在无按钮组时再补 4px 是重复的，
                // 导致侧边栏开关时 Settings/切换按钮横跳 4px。
                right: 0.0,
                bottom: 0.0,
            });

        if let Some(left) = left_controls {
            content = content.push(left);
        }
        content = content.extend(self.left);
        content = content.push(space::horizontal());
        for element in self.center {
            content = content.push(element);
        }
        content = content.push(space::horizontal());
        // 右槽：成员间距 gap_1（4px）+ 右缘 pr_1（4px），与上游右组
        // `h_flex().pr_1().gap_1()` 同款。
        let mut right_slot = row![]
            .spacing(RIGHT_SLOT_SPACING)
            .padding([0.0, RIGHT_SLOT_PADDING]);
        for element in self.right {
            right_slot = right_slot.push(element);
        }
        content = content.push(right_slot);
        if let Some(right) = right_controls {
            content = content.push(right);
        }

        let bar = container(content)
            .width(Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(background)),
                ..container::Style::default()
            });

        // 整条拖拽；按钮自己会吃掉按下事件（`mouse_area` 见到子控件 capture 就
        // 不再处理），所以按按钮不会顺带拖窗口 —— 与上游在按钮组上
        // `stop_propagation` 同一个效果。
        match (self.on_drag, self.on_double_click) {
            (Some(on_drag), Some(on_double_click)) => mouse_area(bar)
                .on_press(on_drag)
                .on_double_click(on_double_click)
                .into(),
            (Some(on_drag), None) => mouse_area(bar).on_press(on_drag).into(),
            (None, Some(on_double_click)) => mouse_area(bar).on_double_click(on_double_click).into(),
            (None, None) => bar.into(),
        }
    }
}

/// 一侧的窗口按钮组；一侧一个按钮都没配就整个不画。
///
/// 按钮按 [`WindowButtonLayout`] 里给的顺序排，组内间距/内边距照 zed
/// `LinuxWindowControls` 的 `gap_3()`/`px_3()`。
pub fn controls_group<'a, Message: Clone + 'a>(
    theme: &'a AppTheme,
    buttons: &[Option<WindowControl>; MAX_BUTTONS_PER_SIDE],
    map: &dyn Fn(WindowControl) -> Message,
) -> Option<Element<'a, Message>> {
    controls_group_with_padding(
        theme,
        buttons,
        map,
        iced::Padding::from([0.0, CAPTION_GROUP_PADDING]),
    )
}

/// 与 [`controls_group`] 相同，但可指定组内边距。
///
/// 用途：标题栏让位给侧边栏时，侧边栏 header 画的窗口按钮组离切换按钮太远
/// （默认左右各 12px），可以只调小靠切换按钮那一侧，右侧仍留 12px 贴窗口边缘。
pub fn controls_group_with_padding<'a, Message: Clone + 'a>(
    theme: &'a AppTheme,
    buttons: &[Option<WindowControl>; MAX_BUTTONS_PER_SIDE],
    map: &dyn Fn(WindowControl) -> Message,
    padding: iced::Padding,
) -> Option<Element<'a, Message>> {
    let mut group = Row::new()
        .spacing(CAPTION_GROUP_SPACING)
        .padding(padding);
    let mut any = false;
    for button in buttons.iter().flatten() {
        any = true;
        group = group.push(caption_button(theme, *button, map));
    }
    any.then(|| group.into())
}

/// 一个窗口按钮。
///
/// 样式抄 zed 的 `LinuxWindowControls`（同机可见的那套）：20×20 的圆形悬停块
/// （`ghost_element_hover`）、16px 图标、图标色 `icon`/悬停 `icon_muted` ——
/// 关闭键**不做**红底白字，那是 Windows 版 `WindowsCaptionButton` 的规格，
/// Linux 上游没有。图标与 aa-zed 侧 `WindowControlType::icon` 同款（`aa_icons`
/// 内嵌的 `Generic*` SVG）；iced 的 svg `color` 过滤器保 alpha 换 RGB，SVG 里
/// 写死的笔画色会被整体替换，主题色跟得上来。
fn caption_button<'a, Message: Clone + 'a>(
    theme: &'a AppTheme,
    control: WindowControl,
    map: &dyn Fn(WindowControl) -> Message,
) -> Element<'a, Message> {
    let colors = theme.colors();

    let button = button(
        // iced 的 Button 不居中子元素（纯 padded 布局）——图标包容器居中
        // （盒尺寸固定 20×20，Fill 安全）。
        container(
            image::Image::new(image_handle(control.icon(), IconSize::Medium, colors.icon))
                .width(CAPTION_ICON_SIZE)
                .height(CAPTION_ICON_SIZE),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center),
    )
    .width(Length::Fixed(CAPTION_BUTTON_WIDTH))
    .height(Length::Fixed(CAPTION_BUTTON_WIDTH))
    .padding(0)
    .on_press(map(control))
    .style(move |_, status| {
        // 悬停/按下的底色是同色圆形小块（半径取边长一半 = 圆），与上游
        // `rounded_2xl` 在 20px 盒子上的实际观感一致。
        let background = match status {
            button::Status::Hovered | button::Status::Pressed => Some(colors.ghost_element_hover),
            _ => None,
        };
        button::Style {
            background: background.map(Background::Color),
            text_color: colors.text,
            border: Border {
                radius: (CAPTION_BUTTON_WIDTH / 2.0).into(),
                ..Border::default()
            },
            ..button::Style::default()
        }
    });

    // iced 的 `button` 不收 id；套一层零内边距容器把测试用的稳定 id 挂上去
    // （容器原样包住按钮，点击落点就是按钮中心）。
    container(button).id(control.id()).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use aa_theme_iced::Theme;
    use iced::widget::text;

    static THEME: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(Theme::dark);

    #[derive(Debug, Clone, PartialEq, Eq)]
    enum Msg {
        Drag,
        Control(WindowControl),
    }

    /// 一条带窗口按钮与拖拽的标题栏，两端各塞一个标记。
    fn bar() -> Element<'static, Msg> {
        TitleBar::new(&THEME)
            .text_size(16.)
            .left(text("File"))
            .right(text("99%"))
            .window_controls(true)
            .on_drag(Msg::Drag)
            .on_window_control(Msg::Control)
            .into_element()
    }

    #[test]
    fn the_height_is_one_and_three_quarter_lines_with_a_floor() {
        // 1.75 × 16 = 28 → 触到 34 的下限。
        assert_eq!(platform_title_bar_height(16.), TITLE_BAR_MIN_HEIGHT);
        // 字号大到 1.75 倍超过下限时按比例长。
        assert_eq!(platform_title_bar_height(24.), 42.);
    }

    #[test]
    fn the_bar_renders_the_slots_on_both_ends() {
        let mut ui = iced_test::simulator(bar());
        assert!(ui.find("File").is_ok(), "左侧内容要画出来");
        assert!(ui.find("99%").is_ok(), "右侧内容要画出来");
        assert!(
            ui.find(WindowControl::Close.id()).is_ok(),
            "关闭键（按 id 找：图标是 SVG，没有可查的文本）"
        );
    }

    #[test]
    fn clicking_a_window_control_reports_it() {
        for control in [WindowControl::Minimize, WindowControl::Maximize] {
            let mut ui = iced_test::simulator(bar());
            assert!(ui.click(control.id()).is_ok(), "点得到 {control:?}");
            let messages: Vec<Msg> = ui.into_messages().collect();
            assert_eq!(messages, vec![Msg::Control(control)]);
        }
    }

    /// 按窗口按钮**不该**同时拖窗口：按钮吃掉了按下事件（上游是在按钮组上
    /// `stop_propagation`）。
    #[test]
    fn clicking_a_button_does_not_start_a_drag() {
        let mut ui = iced_test::simulator(bar());
        assert!(ui.click(WindowControl::Close.id()).is_ok());
        let messages: Vec<Msg> = ui.into_messages().collect();
        assert!(
            !messages.contains(&Msg::Drag),
            "点按钮不该拖窗口：{messages:?}"
        );
    }

    /// 空白处按下就是拖窗口。
    #[test]
    fn clicking_the_empty_area_starts_a_drag() {
        let mut ui = iced_test::simulator(bar());
        let bounds = ui
            .find("File")
            .expect("左侧内容")
            .visible_bounds()
            .expect("可见");
        // 往右挪开一点，落在左边内容与右边内容之间的空白里。
        ui.point_at(iced::Point::new(bounds.x + 120.0, bounds.center_y()));
        ui.simulate([
            iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
            iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                iced::mouse::Button::Left,
            )),
        ]);
        let messages: Vec<Msg> = ui.into_messages().collect();
        assert_eq!(messages, vec![Msg::Drag], "空白处按下应产出拖拽消息");
    }

    /// 不画按钮时，那一段也是拖拽区（没有按钮可点）。
    #[test]
    fn without_controls_the_bar_has_no_caption_buttons() {
        let mut ui = iced_test::simulator(
            TitleBar::new(&THEME)
                .left(text("File"))
                .on_drag(Msg::Drag)
                .into_element(),
        );
        assert!(ui.find("File").is_ok());
        assert!(
            ui.find(WindowControl::Close.id()).is_err(),
            "没接消息就不画按钮（画了也点不动）"
        );
    }

    /// GNOME 语法的 button-layout：冒号分左右、未识别的名字忽略、重复只收
    /// 第一次、每侧最多三个 —— 与上游 `WindowButtonLayout::parse` 同一套规则。
    #[test]
    fn the_button_layout_parses_the_gnome_grammar() {
        let layout = WindowButtonLayout::parse("close,minimize:maximize").unwrap();
        assert_eq!(
            layout.left,
            [
                Some(WindowControl::Close),
                Some(WindowControl::Minimize),
                None
            ]
        );
        assert_eq!(layout.right, [Some(WindowControl::Maximize), None, None]);

        // 没有冒号 = 全在右；menu/appmenu 不是三键之一，忽略。
        let layout = WindowButtonLayout::parse("menu,maximize,minimize,close,appmenu").unwrap();
        assert!(layout.left.iter().all(Option::is_none));
        assert_eq!(
            layout.right,
            [
                Some(WindowControl::Maximize),
                Some(WindowControl::Minimize),
                Some(WindowControl::Close)
            ]
        );

        // 一个可识别的按钮都没有 → 报错（上游同款行为）。
        assert!(WindowButtonLayout::parse("menu,appmenu").is_err());
    }

    /// KDE 的按钮字母码：`I`=最小化、`A`=最大化、`X`=关闭（用户的 kwinrc
    /// `ButtonsOnLeft=XAI` 就是这个顺序），其余字母忽略。
    #[test]
    fn kde_button_letters_map_to_window_controls() {
        assert_eq!(
            WindowButtonLayout::parse_kde_buttons("XAI"),
            [
                Some(WindowControl::Close),
                Some(WindowControl::Maximize),
                Some(WindowControl::Minimize)
            ]
        );
        // 最多三个，后面的丢掉。
        assert_eq!(
            WindowButtonLayout::parse_kde_buttons("XAIM"),
            [
                Some(WindowControl::Close),
                Some(WindowControl::Maximize),
                Some(WindowControl::Minimize)
            ]
        );
    }

    /// 布局跟随：把关闭键配到左边，按钮组就画在内容之前；右侧没配就不画。
    #[test]
    fn the_button_layout_can_put_the_close_button_on_the_left() {
        let mut ui = iced_test::simulator(
            TitleBar::new(&THEME)
                .left(text("File"))
                .window_controls(true)
                .button_layout(WindowButtonLayout {
                    left: [Some(WindowControl::Close), None, None],
                    right: [None; MAX_BUTTONS_PER_SIDE],
                })
                .on_drag(Msg::Drag)
                .on_window_control(Msg::Control)
                .into_element(),
        );
        assert!(ui.find("File").is_ok(), "内容插槽照常渲染");
        assert!(ui.find(WindowControl::Close.id()).is_ok(), "关闭键画在左侧");
        assert!(
            ui.find(WindowControl::Minimize.id()).is_err(),
            "右侧没配按钮就不画"
        );
    }

    /// 兜底布局（没递 button_layout 时）与上游 linux_default 一致：全在右。
    #[test]
    fn the_default_layout_puts_all_controls_on_the_right() {
        let mut ui = iced_test::simulator(
            TitleBar::new(&THEME)
                .left(text("File"))
                .window_controls(true)
                .on_drag(Msg::Drag)
                .on_window_control(Msg::Control)
                .into_element(),
        );
        for control in [
            WindowControl::Minimize,
            WindowControl::Maximize,
            WindowControl::Close,
        ] {
            assert!(ui.find(control.id()).is_ok(), "兜底布局 {control:?} 在右");
        }
    }
}
