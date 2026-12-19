// SPDX-License-Identifier: GPL-3.0-only
//! 面板右侧「控件」类自绘（M3 / EDT-16 / OUT-2）：开关胶囊、主题单选、只读说明文本。
//! 从 `draw` 拆出（ADR 0041 的保存页与子页签把那边撑过 300 行）：
//! 那边只保留「整体构图 + 行分发」，具体控件怎么画在这里。

use tiny_skia::Pixmap;

use crate::overlay::geometry::SelRect;
use crate::overlay::shape::{rounded_rect, rounded_rect_outline};
use crate::settings::ThemeSetting;

use super::Panel;
use super::controls::{Row, RowId};

/// 某个开关行当前是否为「开」。返回 `None` 表示该行不是开关。
///
/// **禁止在这里用 `_ => false` 兜底**：漏了映射的开关会永远画成「关」，
/// 但点击仍在翻 `config` 并写盘——界面与配置分叉，用户看着像「点不开」。
/// （`RowId::KeyHints` 就这么漏了，见 `every_toggle_row_has_a_state_mapping`。）
pub(super) fn toggle_on(panel: &Panel, id: RowId) -> Option<bool> {
    Some(match id {
        RowId::Autostart => panel.autostart_state.shows_enabled(),
        RowId::ConfirmCancel => panel.config.confirm_cancel,
        // 贴图位置（M2b）：开 = 屏幕中间，关 = 截图原位置
        // 双击选区空白（ADR 0036）：开 = 贴图，关 = 复制
        RowId::DoubleClick => panel.config.double_click_action == crate::settings::DoubleClickAction::Pin,
        // 窗口吸附（CAP-6 / ADR 0037）：开 = 悬停预览窗口矩形，关 = 只有自由框选
        RowId::WindowSnap => panel.config.window_snap,
        // 控件级捕捉（ADR 0039）：开 = 在整窗上再下钻到 UIA 子控件
        RowId::ControlSnap => panel.config.control_snap,
        // 首屏快捷键提示（ADR 0057）：纯视觉偏好，关掉不影响任何按键
        // 首屏快捷键提示（ADR 0057）：纯视觉偏好，关掉不影响任何按键
        RowId::KeyHints => panel.config.key_hints,
        // 屏幕吸色（issue #281）：关掉后不画取色浮层，但快捷键与输出行为照旧
        RowId::ColorPicker => panel.config.color_picker,
        // 快速保存的两个开关（OUT-2 / ADR 0041）
        RowId::DropWheel => panel.config.drop.wheel_zoom,
        RowId::DropMenu => panel.config.drop.click_menu,
        RowId::DropArrange => panel.config.drop.menu_arrange,
        RowId::DropMenuEdit => panel.config.drop.menu_edit,
        RowId::DropEnabled => panel.config.drop.enabled,
        RowId::DropEnlarge => panel.config.drop.enlarge,
        RowId::DropAnimate => panel.config.drop.animate_close,
        RowId::DropEdit => panel.config.drop.edit,
        RowId::DropKeep => panel.config.drop.keep_files,
        RowId::DropShadow => panel.config.drop.shadow,
        RowId::DropRounded => panel.config.drop.rounded,
        RowId::DropOverlap => panel.config.drop.allow_overlap,
        RowId::SaveNotify => panel.config.quick_save.notify,
        RowId::SaveCopy => panel.config.quick_save.also_copy,
        // 工具栏元素显隐（EDT-16）：纯视觉开关，默认全开
        RowId::Toolbar(slot) => panel.config.toolbar.visible(slot),
        _ => return None,
    })
}

/// 开关：胶囊轨道 + 白色滑钮。状态按行类型取。
pub(super) fn draw_toggle(pixmap: &mut Pixmap, panel: &Panel, row: &Row) {
    let on = toggle_on(panel, row.id).unwrap_or(false);
    let p = panel.palette;
    let s = panel.scale;
    let c = &row.control;
    let tw = (super::controls::TOGGLE_W as f32 * s) as i32;
    let th = (32.0 * s) as i32;
    let tx = c.x + c.w - tw;
    let ty = c.y + (c.h - th) / 2;
    let track = SelRect {
        x: tx,
        y: ty,
        w: tw,
        h: th,
    };
    if on {
        rounded_rect(pixmap, track, th as f32 / 2., p.toggle_on, None);
    } else {
        rounded_rect(pixmap, track, th as f32 / 2., p.border, None);
        let inset = (2. * s).round() as i32;
        let inside = SelRect {
            x: tx + inset,
            y: ty + inset,
            w: tw - inset * 2,
            h: th - inset * 2,
        };
        rounded_rect(pixmap, inside, inside.h as f32 / 2., p.toggle_off, None);
    }
    let kd = (if on { 24. } else { 16. } * s) as i32;
    let center = if on { tx + tw - th / 2 } else { tx + th / 2 };
    let knob = SelRect {
        x: center - kd / 2,
        y: ty + (th - kd) / 2,
        w: kd,
        h: kd,
    };
    rounded_rect(
        pixmap,
        knob,
        kd as f32 / 2.,
        if on {
            if panel.config.accent == 0 {
                [0, 75, 53, 255]
            } else {
                p.on_accent
            }
        } else {
            p.border
        },
        None,
    );
}

/// 主题单选：○ 外圈 + 选中时 ● 内圈。
pub(super) fn draw_radio(pixmap: &mut Pixmap, panel: &Panel, row: &Row) {
    let p = panel.palette;
    let s = panel.scale;
    let selected = match row.id {
        RowId::ThemeFollow => panel.config.theme == ThemeSetting::Follow,
        RowId::ThemeLight => panel.config.theme == ThemeSetting::Light,
        RowId::ThemeDark => panel.config.theme == ThemeSetting::Dark,
        // 界面缩放（CAP-5）：选项与行 ID 的映射集中在 `controls`
        _ => false,
    };
    let c = &row.control;
    let d = (20.0 * s) as i32;
    let ring = SelRect {
        x: c.x + c.w - d - (16. * s) as i32,
        y: c.y + (c.h - d) / 2,
        w: d,
        h: d,
    };
    rounded_rect_outline(
        pixmap,
        ring,
        (d / 2) as f32,
        if selected { p.accent } else { p.text_dim },
    );
    if selected {
        let inset = (d as f32 * 0.28) as i32;
        let dot = SelRect {
            x: ring.x + inset,
            y: ring.y + inset,
            w: d - inset * 2,
            h: d - inset * 2,
        };
        rounded_rect(pixmap, dot, (dot.h / 2) as f32, p.accent, None);
    }
}

/// 只读行：右侧说明文本。
pub(super) fn draw_readonly(pixmap: &mut Pixmap, panel: &Panel, row: &Row) {
    // 保存位置 / 预览两行的值由 `savepage` 绘（右对齐 + 尾部截断；ADR 0041）
    if matches!(row.id, RowId::QuickPreview | RowId::QuickDir) {
        super::savepage::draw(pixmap, panel, row);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::panel::controls::{Item, RowKind, Section};

    /// 守门：每页每个 `RowKind::Toggle` 行都必须有状态映射。
    /// 兜底成 `false` 会让开关永远画成「关」，但点击仍会翻配置——
    /// 用户看到的是「默认关却还在提示、开关点不开」。
    #[test]
    fn every_toggle_row_has_a_state_mapping() {
        for sec in Section::ALL {
            let panel = Panel::for_test(sec, crate::theme::Theme::Dark);
            let layout = panel.layout();
            for item in &layout.items {
                let Item::Row(r) = item else { continue };
                if r.kind == RowKind::Toggle {
                    assert!(
                        toggle_on(&panel, r.id).is_some(),
                        "{sec:?} 页的 {:?} 是开关行却没有状态映射（会永远画成关）",
                        r.id
                    );
                }
            }
        }
    }
}
