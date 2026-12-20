// SPDX-License-Identifier: GPL-3.0-only
//! 配置（SYS-5）：`%APPDATA%\snipdrop\config-v2.toml`，缺失或损坏时回退默认值。
//!
//! 分工：本文件根结构 `Config` 与默认值，`types` 配置枚举与保存偏好，

mod drop_config;
mod menu;
pub use drop_config::{Corner, DropConfig};
pub use menu::{MenuAction, MenuConfig};
pub mod hotkey;
mod load;
pub mod panel;
pub mod quick_save;
pub mod toolbar;
mod types;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

use crate::i18n::LangPref;

pub use hotkey::{HotkeyConfig, ToolKeys, UNBOUND};
pub use quick_save::{ExistingFile, QuickSaveConfig, SaveFormat};
pub use toolbar::{GroupState, ToolbarConfig, ToolbarGroup, ToolbarSlot};
pub use types::{DoubleClickAction, NameStyle, PinPosition, SavePrefs, ThemeSetting, UiScale};

/// 根配置。所有字段带默认值，旧配置文件缺字段时自动补齐。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// 界面语言（I18N-1，issue #151 / ADR 0047）：English / 简体中文 / 跟随系统。
    pub language: LangPref,
    pub theme: ThemeSetting,
    pub accent: u8,
    pub hotkey: HotkeyConfig,
    /// 覆盖层工具切换键（M3）。
    pub tool_keys: ToolKeys,
    /// 是否已提示过无修饰键热键风险（避免每次启动弹窗）。
    pub hotkey_warned: bool,
    /// 贴图初始位置（M2b）。
    pub pin_position: PinPosition,
    /// 双击选区空白的动作（ADR 0036，默认复制）。
    pub double_click_action: DoubleClickAction,
    /// 窗口吸附（CAP-6，ADR 0037，默认开）：悬停高亮光标下的窗口矩形，单击即选中（issue #62）。
    /// 关掉后行为与未实现本项时完全一致。
    pub window_snap: bool,
    /// 控件级捕捉（CAP-6 二级，ADR 0039，默认开）：在整窗吸附上再下钻到 UIA 子控件，滚轮上下爬层级。
    /// UIA 不可用 / 目标无响应的窗口会自动降级到整窗，不报错也不卡。
    pub control_snap: bool,
    /// 首屏快捷键提示（ADR 0067，默认关）：没有选区时在屏幕左侧列出
    /// 全屏 / 上次区域 / 退出，鼠标靠近时让位到另一个角。纯视觉偏好，关掉不影响任何按键。
    pub key_hints: bool,
    /// 屏幕吸色（issue #255 / ADR 0055，issue #281 加开关，默认开）：没有选区时在光标旁
    /// 显示放大镜与色值。关掉后移动态不显示取色浮层，`C` / `Shift` / 方向键微调也一并失效。
    pub color_picker: bool,
    /// 贴图 1px 蓝色边框（M2b，默认开）。
    pub pin_border: bool,
    pub pin_color: [u8; 3],
    pub pin_width: u8,
    pub pin_capturable: bool,
    pub wheel_speed: bool,
    pub menu: MenuConfig,
    /// 覆盖层界面缩放（CAP-5，默认自动）：4K@100% 这类高密度屏需要手动放大。
    pub ui_scale: UiScale,
    /// 工具栏 2 个纯色块的颜色（EDT-7 / EDT-19）：双击色块取色改写，缺省为红 / 橙黄。
    /// 第 3 格是渐变色块，不存颜色（`Gradient` 不写配置，详见 ADR 0043）。
    pub swatch_colors: [[u8; 4]; crate::editor::SOLID_COUNT],
    /// 上次选中的色块下标（0..`SWATCH_COUNT`，含渐变色块）：下次截图沿用。
    pub color_index: usize,
    /// 当前线型（EDT-18，issue #168）：跨截图记忆，缺省为实线。
    pub line_style: crate::editor::LineStyle,
    /// 新建徽标的形态（EDT-20，issue #186）：跨截图记忆，缺省为自动编号。
    #[serde(default)]
    pub badge_mark: crate::editor::BadgeMark,
    /// 取色器的色值格式（issue #255）：跨截图记忆，缺省为 HEX。
    /// 批量取色时要 RGB 就不必每次重新切。
    #[serde(default)]
    pub picker_format: crate::overlay::picker::Format,
    /// 有未保存标注时取消截图先弹确认框（OUT-3 / ADR 0027，默认开）；关闭后直接退出（issue #120）。
    pub confirm_cancel: bool,
    /// 工具栏可见性（EDT-16，issue #143）：纯视觉偏好，只存隐藏集合、默认全可见。
    pub toolbar: ToolbarConfig,
    /// 另存为对话框的文件名模板。
    pub name_style: NameStyle,
    /// 快速保存（OUT-2 / ADR 0041）：路径模板、格式、同名策略与通知 / 剪贴板开关。
    pub quick_save: QuickSaveConfig,
    pub drop: DropConfig,
    /// 上次保存用的格式扩展名（OUT-2，运行时记忆）：保存对话框下次默认选中该格式。
    pub last_save_ext: Option<String>,
    /// 上次保存的目录（OUT-2，运行时记忆）：保存对话框下次的初始位置。
    pub last_save_dir: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: LangPref::Auto,
            theme: ThemeSetting::Follow,
            accent: crate::theme::DEFAULT_ACCENT,
            hotkey: HotkeyConfig::default(),
            tool_keys: ToolKeys::default(),
            hotkey_warned: false,
            pin_position: PinPosition::Original,
            double_click_action: DoubleClickAction::Copy,
            window_snap: true,
            control_snap: true,
            key_hints: false,
            color_picker: true,
            pin_border: true,
            pin_color: [30, 144, 255],
            pin_width: 1,
            pin_capturable: true,
            wheel_speed: false,
            menu: MenuConfig::default(),
            ui_scale: UiScale::Auto,
            swatch_colors: crate::editor::DEFAULT_COLORS,
            color_index: 0,
            line_style: crate::editor::LineStyle::Solid,
            badge_mark: crate::editor::BadgeMark::Num,
            picker_format: crate::overlay::picker::Format::Hex,
            confirm_cancel: true,
            toolbar: ToolbarConfig::default(),
            name_style: NameStyle::DateTime,
            quick_save: QuickSaveConfig::default(),
            drop: DropConfig::default(),
            last_save_ext: None,
            last_save_dir: None,
        }
    }
}
