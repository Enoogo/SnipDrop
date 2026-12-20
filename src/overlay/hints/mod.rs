// SPDX-License-Identifier: GPL-3.0-only
//! 截图帮助（CAP-10 / ADR 0063）。仅点击信息图标展开，帮助本身不进入选区。
mod draw;
use super::Overlay;
use super::geometry::{SelRect, in_rect, union_rect};
use crate::i18n::OverlayKey as K;
use crate::settings::hotkey::key_name;

#[derive(Default)]
pub(super) struct Hints {
    pub(super) rect: Option<SelRect>,
    open: bool,
    pub(super) pressed: bool,
}

impl Overlay {
    fn hints_visible(&self) -> bool {
        self.key_hints
            && !self.locked_selection
            && self.selection.is_none()
            && self.drag.is_none()
            && self.text_edit.is_none()
            && self.doc.is_empty()
    }

    fn hints_rows(&self) -> Vec<(String, &'static str)> {
        let mut rows = rows_for(
            self.fullscreen_key,
            self.last_area_key,
            self.control_snap && self.window_snap && !self.precision.wheel_speed,
            self.recapture_key,
            self.recapture_modifiers,
        );
        let keys = &self.local_keys;
        if self.precision.wheel_speed {
            rows.push((
                K::HintWheelKey.text().into(),
                crate::i18n::SettingsKey::WheelSpeed.text(),
            ));
        }
        let mut add = |key, label| {
            if key != 0 {
                rows.push((key_name(key, 0), label))
            }
        };
        add(keys.ratio_key, crate::i18n::SettingsKey::KeyRatio.text());
        if self.color_picker {
            add(keys.color_format_key, K::PickerHintFormat.text());
            add(keys.color_copy_key, K::PickerHintCopy.text());
        }
        add(keys.exit_key, K::HintExit.text());
        rows
    }

    fn desired_rect(&mut self) -> Option<SelRect> {
        if !self.hints_visible() {
            self.hints.open = false;
            return None;
        }
        let side = self.ui.px(32.);
        let size = if self.hints.open {
            draw::panel_size(&self.hints_rows(), self.ui)?
        } else {
            (side, side)
        };
        Some(draw::place_panel(size, self.display.height() as i32, self.ui))
    }

    pub(super) fn draw_hints(&mut self, r: SelRect) {
        if self.hints.open {
            let rows = self.hints_rows();
            draw::paint(&mut self.display, r, &rows, self.ui);
        } else {
            super::shape::rounded_rect(&mut self.display, r, self.ui.f(16.), [28, 28, 28, 224], None);
            crate::info::icon(&mut self.display, r, [255, 255, 255, 255]);
        }
    }

    pub(super) fn click_help(&mut self, x: i32, y: i32) -> bool {
        if !self.hints.rect.is_some_and(|r| in_rect(r, x, y)) {
            return false;
        }
        self.hints.open = !self.hints.open;
        self.hints.pressed = true;
        self.sync_hints();
        true
    }

    pub(in crate::overlay) fn sync_hints(&mut self) {
        let old = self.hints.rect;
        let next = self.desired_rect();
        if next == old {
            return;
        }
        self.hints.rect = next;
        if let Some(d) = union_rect(old, next) {
            self.repaint(d);
        }
    }

    pub(crate) fn prime_hints(&mut self) {
        self.hints.rect = self.desired_rect();
        if let Some(r) = self.hints.rect {
            self.draw_region(r);
        }
    }

    pub(in crate::overlay) fn reset_hints(&mut self) {
        self.hints = Hints::default();
    }
}

/// 行表（纯函数，便于单测）：未绑定的键整行不列，`顺序 = 全屏 / 上次区域 / 滚轮 / 再次截图 / 退出`。
///
/// **只列此刻按了就有效果的键**（ADR 0057 §1）：`Enter` / `Ctrl+S` / `F3` / `S` / 工具键都要先有选区
/// 或先选工具，摆出来只会让人按了没反应。
fn rows_for(
    fullscreen_key: u32,
    last_area_key: u32,
    control_snap: bool,
    recapture_key: u32,
    recapture_modifiers: u32,
) -> Vec<(String, &'static str)> {
    let mut rows = Vec::new();
    if fullscreen_key != crate::settings::UNBOUND {
        rows.push((key_name(fullscreen_key, 0), K::HintFullscreen.text()));
    }
    if last_area_key != crate::settings::UNBOUND {
        rows.push((key_name(last_area_key, 0), K::HintLastArea.text()));
    }
    // 控件级捕捉开着时才列「滚轮切层级」：关掉后滚轮就真的是滚轮了（ADR 0039）
    if control_snap {
        rows.push((K::HintWheelKey.text().to_string(), K::HintWheelLevel.text()));
    }
    // 再次截图（issue #118）：只在普通截图里注册（贴图编辑模式不注册）
    if recapture_key != crate::settings::UNBOUND {
        rows.push((key_name(recapture_key, recapture_modifiers), K::HintRecapture.text()));
    }
    // Esc 硬编码（与 `cancel_hint` 同一口径：它不进设置面板键帽表）
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fresh_state_is_collapsed() {
        let h = Hints::default();
        assert!(!h.open && !h.pressed && h.rect.is_none());
    }

    #[test]
    fn rows_list_only_effective_keys() {
        let rows = rows_for(0x46, 0x52, true, 0x70, 0x4);
        let keys: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
        // 全屏 F / 上次区域 R / 滚轮 / 再次截图 Shift+F1/ 退出 Esc
        let wheel = K::HintWheelKey.text();
        assert_eq!(keys, vec!["F", "R", wheel, "Shift+F1"], "{keys:?}");
    }

    /// 未绑定的键整行不列（ADR 0057 §1）：用户把「全屏」/「上次区域」/「再次截图」清空后，
    /// 提示不能仍写着按了没反应的键名。
    #[test]
    fn unbound_keys_are_not_listed() {
        let rows = rows_for(
            crate::settings::UNBOUND,
            crate::settings::UNBOUND,
            true,
            crate::settings::UNBOUND,
            0,
        );
        let keys: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
        assert_eq!(keys, vec![K::HintWheelKey.text()], "{keys:?}");
    }

    /// 控件级捕捉关掉后滚轮就真的是滚轮（ADR 0039）：滚轮那行不能还挂着。
    #[test]
    fn wheel_row_follows_control_snap() {
        let on = rows_for(0x46, 0x52, true, 0x70, 0x4);
        let off = rows_for(0x46, 0x52, false, 0x70, 0x4);
        assert_eq!(on.len(), off.len() + 1, "关掉后应少一行");
        assert!(
            off.iter().all(|r| r.1 != K::HintWheelLevel.text()),
            "关掉后不应列出滚轮"
        );
    }
}
