// SPDX-License-Identifier: GPL-3.0-only
//! OUT-5 · 缩略图菜单、滚轮与拖放修饰键
use super::{CONFIG, WINDOWS, reflow, reflow_after};
use crate::{
    app::popmenu,
    i18n::SettingsKey as K,
    settings::{Config, hotkey::*},
};
use std::cell::Cell;
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

thread_local! {
    static COPY: Cell<(u32,u32)>=const{Cell::new((UNBOUND,0))};
}
pub(crate) fn preferences(cfg: &Config) {
    COPY.set((cfg.hotkey.copy_drop_key, cfg.hotkey.copy_drop_modifiers));
    crate::theme::set_menu_theme(cfg);
}
pub(super) fn copy_held() -> bool {
    let (key, mods) = COPY.get();
    let down = |vk: i32| unsafe { GetAsyncKeyState(vk) < 0 };
    key != UNBOUND
        && down(key as i32)
        && (mods & MOD_CTRL_BIT == 0 || down(0x11))
        && (mods & MOD_SHIFT_BIT == 0 || down(0x10))
        && (mods & MOD_ALT_BIT == 0 || down(0x12))
        && (mods & MOD_WIN_BIT == 0 || down(0x5b) || down(0x5c))
}

pub(super) fn menu(hwnd: HWND) {
    let d = CONFIG.get();
    if !d.click_menu || !live(hwnd) {
        return;
    }
    let mut items = Vec::new();
    if d.menu_arrange {
        items.push(popmenu::Item {
            id: 41101,
            text: K::DropArrange.text(),
            separator_before: false,
        });
    }
    if d.menu_edit {
        items.push(popmenu::Item {
            id: 41102,
            text: K::DropMenuEdit.text(),
            separator_before: false,
        });
    }
    if items.is_empty() {
        return;
    }
    super::close::hover(hwnd, false);
    let image = WINDOWS.with_borrow(|list| list.iter().find(|(id, _)| *id == hwnd).map(|(_, p)| p.placed));
    match popmenu::popup_avoiding(hwnd, items, crate::theme::menu_theme(), image) {
        Some(41101) => arrange(),
        Some(41102) if live(hwnd) => super::super::request_edit(hwnd),
        _ => {}
    }
}
fn live(hwnd: HWND) -> bool {
    WINDOWS.with_borrow(|list| list.iter().any(|(id, p)| *id == hwnd && p.closing.is_none()))
}
pub(super) fn arrange() {
    // 列表只按截图完成顺序追加，置顶、移动、删除都不改变其余项的相对次序。
    WINDOWS.with_borrow_mut(|list| {
        for (_, p) in list {
            p.manual = None;
            p.pushed = false;
        }
    });
    reflow();
}

pub(super) fn wheel(hwnd: HWND, delta: i16, lp: LPARAM) {
    if !CONFIG.get().wheel_zoom || delta == 0 {
        return;
    }
    let x = lp.0 as i16 as i32;
    let y = (lp.0 >> 16) as i16 as i32;
    let work = crate::app::work_area_at(x, y);
    let changed = WINDOWS.with_borrow_mut(|list| {
        let Some((_, p)) = list.iter_mut().find(|(id, _)| *id == hwnd) else {
            return false;
        };
        let r = p.placed;
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        if w < 1 || h < 1 {
            return false;
        }
        let (iw, ih) = (p.image.width() as f64, p.image.height() as f64);
        let max = ((work.right - work.left) as f64 / iw).min((work.bottom - work.top) as f64 / ih);
        let factor = 1.15_f64.powf(f64::from(delta) / 120.);
        let edge = (w.max(h) as f64 * factor).round();
        let scale = (edge.max(32.) / iw.max(ih)).min(max);
        let (nw, nh) = (
            ((iw * scale).round() as i32).max(1),
            ((ih * scale).round() as i32).max(1),
        );
        if (nw, nh) == (w, h) || (delta < 0 && nw.max(nh) >= w.max(h)) {
            return false;
        }
        let left = (x - ((x - r.left) as f64 * nw as f64 / w as f64).round() as i32)
            .clamp(work.left, (work.right - nw).max(work.left));
        let top = (y - ((y - r.top) as f64 * nh as f64 / h as f64).round() as i32)
            .clamp(work.top, (work.bottom - nh).max(work.top));
        // 第一次超出预览分辨率时按需取回原图，连续滚动不重复解码。
        if (nw > iw as i32 || nh > ih as i32) && !p.loaded_full {
            if p.identity.is_some()
                && super::file::record(&p.path) == p.identity
                && let Some(src) = p.path.to_str().and_then(crate::render::image_asset::decode)
            {
                p.image = std::sync::Arc::new(src);
            }
            p.loaded_full = true;
        }
        p.size = (nw, nh);
        p.manual = Some(RECT {
            left,
            top,
            right: left + nw,
            bottom: top + nh,
        });
        true
    });
    if changed {
        reflow_after(Some(hwnd));
    }
}
