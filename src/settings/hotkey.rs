// SPDX-License-Identifier: GPL-3.0-only
//! 快捷键配置（SYS-2）：每项独立虚拟键码 + 修饰键位标志。
//! 从 `settings::mod` 拆出（原文件已接近单文件规模上限）；`mod.rs` 原样转出，
//! 外部引用 `crate::settings::HotkeyConfig` 等无需改动。

use serde::{Deserialize, Serialize};
use windows::Win32::UI::Input::KeyboardAndMouse::{MAPVK_VK_TO_CHAR, MapVirtualKeyW};

use crate::i18n::SettingsKey as K;

/// 未绑定语义：虚拟键码为 0 表示「该项不绑定任何键」（SYS-2）。
pub const UNBOUND: u32 = 0;

/// 热键配置：每键独立虚拟键码 + 修饰键位标志（0 = 无修饰键，SYS-2 需提示风险）。
/// 截图与贴图各自持有修饰键，互不影响（M3 修复历史共享缺陷）。
/// 虚拟键码 `UNBOUND`（0）表示该项被用户清空，注册层跳过、显示为「未设置」。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HotkeyConfig {
    /// 截图、贴图和清空缩略图为全局热键。其余按键仅在相应窗口生效。
    pub screenshot_key: u32,
    pub screenshot_modifiers: u32,
    pub pin_key: u32,
    pub pin_modifiers: u32,
    pub recapture_key: u32,
    pub recapture_modifiers: u32,
    pub border_key: u32,
    pub border_modifiers: u32,
    pub longshot_key: u32,
    pub save_key: u32,
    pub save_modifiers: u32,
    pub quick_save_key: u32,
    pub quick_save_modifiers: u32,
    pub fullscreen_key: u32,
    pub last_area_key: u32,
    pub copy_drop_key: u32,
    pub copy_drop_modifiers: u32,
    pub toggle_drop_key: u32,
    pub toggle_drop_modifiers: u32,
    pub ratio_key: u32,
    pub color_format_key: u32,
    pub color_copy_key: u32,
    pub exit_key: u32,
    pub clear_drop_key: u32,
    pub clear_drop_modifiers: u32,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            screenshot_key: 0x53,
            screenshot_modifiers: MOD_CTRL_BIT | MOD_ALT_BIT,
            pin_key: UNBOUND,
            pin_modifiers: 0,
            recapture_key: UNBOUND,
            recapture_modifiers: 0,
            border_key: UNBOUND,
            border_modifiers: 0,
            longshot_key: 0x4C,
            save_key: UNBOUND,
            save_modifiers: 0,
            quick_save_key: UNBOUND,
            quick_save_modifiers: 0,
            fullscreen_key: UNBOUND,
            last_area_key: UNBOUND,
            copy_drop_key: UNBOUND,
            copy_drop_modifiers: 0,
            toggle_drop_key: UNBOUND,
            toggle_drop_modifiers: 0,
            ratio_key: 0x10,
            color_format_key: 0x10,
            color_copy_key: 0x43,
            exit_key: 0x1B,
            clear_drop_key: UNBOUND,
            clear_drop_modifiers: 0,
        }
    }
}

/// 工具切换键（M3）：覆盖层内按数字键切换标注工具，每工具一个虚拟键码；
/// `UNBOUND`（0）= 该项不绑定（SYS-2）。
type ToolKey = u32;
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ToolKeys {
    pub rect: ToolKey,
    pub arrow: ToolKey,
    pub text: ToolKey,
    pub blur: ToolKey,
    pub highlight: ToolKey,
    pub glow: ToolKey,
    /// EDT-12 序号标记。
    pub number: ToolKey,
    /// EDT-13 直线。
    pub line: ToolKey,
    /// EDT-14 椭圆。
    pub ellipse: ToolKey,
    /// EDT-15 手绘自由笔画。
    pub freehand: ToolKey,
    /// ADR 0036 移动选区（框选完成后的缺省态）：按下即回指针模式。
    pub move_key: ToolKey,
    /// EDT-23 水印：数字键 1-0 已被用到，用字母 W（与其他工具键一样可改、参与冲突检测）。
    pub watermark: ToolKey,
}

/// 修饰键位掩码（与 `HotkeyConfig` 的 `*_modifiers` 一致）。
pub const MOD_ALT_BIT: u32 = 1 << 0;
pub const MOD_CTRL_BIT: u32 = 1 << 1;
pub const MOD_SHIFT_BIT: u32 = 1 << 2;
pub const MOD_WIN_BIT: u32 = 1 << 3;

/// 虚拟键 → 显示名（如 F1、Ctrl+C）。未绑定（0）显示为「未设置」。
/// 定义放在配置模块与键码同源：设置面板键帽与截图控件悬浮提示（EDT-10）都要用，
/// 不该让覆盖层反向依赖设置面板的内部布局模块。
pub fn key_name(vk: u32, mods: u32) -> String {
    if vk == UNBOUND {
        return K::KeyUnbound.text().into();
    }
    let mut s = String::new();
    if mods & MOD_CTRL_BIT != 0 {
        s += "Ctrl+";
    }
    if mods & MOD_ALT_BIT != 0 {
        s += "Alt+";
    }
    if mods & MOD_SHIFT_BIT != 0 {
        s += "Shift+";
    }
    if mods & MOD_WIN_BIT != 0 {
        s += "Win+";
    }
    s += &vk_name(vk);
    s
}

/// 虚拟键 → 键名。
pub fn vk_name(vk: u32) -> String {
    match vk {
        0x70..=0x87 => format!("F{}", vk - 0x70 + 1),
        0x10 => "Shift".into(),
        0x11 => "Ctrl".into(),
        0x12 => "Alt".into(),
        0x1B => "Esc".into(),
        0x20 => "Space".into(),
        0x09 => "Tab".into(),
        0x0D => "Enter".into(),
        0x2E => "Del".into(),
        0x08 => "Backspace".into(),
        0x14 => "CapsLock".into(),
        0x23 => "End".into(),
        0x24 => "Home".into(),
        0x21 => "PgUp".into(),
        0x22 => "PgDn".into(),
        0x2D => "Insert".into(),
        0x90 => "NumLock".into(),
        0x91 => "ScrollLock".into(),
        // 少数紧凑键盘把 PrtScn 位置上报为 VK_PAUSE（#67）
        0x13 => "Pause".into(),
        // 鼠标键（ADR 0019）：沿用 winuser.h 的 VK_MBUTTON / VK_XBUTTON* 编号
        0x04 => K::KeyMouseMiddle.text().into(),
        0x05 => K::KeyMouseSide1.text().into(),
        0x06 => K::KeyMouseSide2.text().into(),
        // PrintScreen：无对应字符，直接给键名（#67）
        0x2C => "PrtScn".into(),
        0x27 => "→".into(),
        0x25 => "←".into(),
        0x26 => "↑".into(),
        0x28 => "↓".into(),
        // 常规字符键：MapVirtualKeyW 取键名（组合键 Shift+ 时字符可能大写/符号）
        _ => {
            let ch = unsafe { MapVirtualKeyW(vk, MAPVK_VK_TO_CHAR) } & 0xFFFF;
            if ch != 0 && (ch as u8).is_ascii_graphic() {
                (ch as u8 as char).to_uppercase().to_string()
            } else {
                crate::i18n::fill(K::KeyUnknown.text(), &[("vk", &format!("{vk:#x}"))])
            }
        }
    }
}

impl Default for ToolKeys {
    fn default() -> Self {
        Self {
            rect: 0x31,      // 1
            arrow: 0x32,     // 2
            text: 0x33,      // 3
            blur: 0x34,      // 4
            highlight: 0x35, // 5
            glow: 0x36,      // 6
            number: 0x37,    // 7
            line: 0x38,      // 8
            ellipse: 0x39,   // 9
            freehand: 0x30,  // 0
            move_key: 0x56,  // V
            watermark: 0x57, // W
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 新增的三个工具默认键延续 1-7 数字序列：8（直线）/ 9（椭圆）/ 0（手绘）。
    #[test]
    fn new_tool_keys_default_to_8_9_0() {
        let k = ToolKeys::default();
        assert_eq!(k.line, 0x38, "直线默认键应为 8");
        assert_eq!(k.ellipse, 0x39, "椭圆默认键应为 9");
        assert_eq!(k.freehand, 0x30, "手绘默认键应为 0");
        // 与已有工具键互不重复
        let all = [
            k.rect,
            k.arrow,
            k.text,
            k.blur,
            k.highlight,
            k.glow,
            k.number,
            k.line,
            k.ellipse,
            k.freehand,
            k.move_key,
        ];
        let mut uniq = all.to_vec();
        uniq.sort_unstable();
        uniq.dedup();
        assert_eq!(uniq.len(), all.len(), "工具键默认值不应重复：{all:?}");
    }

    /// ADR 0036：移动键默认 V，且不与其他工具键 / 长截图键撞车。
    #[test]
    fn move_key_defaults_to_v() {
        let k = ToolKeys::default();
        assert_eq!(k.move_key, 0x56, "移动键默认应为 V");
        assert_ne!(k.move_key, HotkeyConfig::default().longshot_key, "不应与长截图键重复");
    }

    #[test]
    fn capture_defaults_to_ctrl_alt_s() {
        let h = HotkeyConfig::default();
        assert_eq!(key_name(h.screenshot_key, h.screenshot_modifiers), "Ctrl+Alt+S");
    }
}
