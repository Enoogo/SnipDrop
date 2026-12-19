// SPDX-License-Identifier: GPL-3.0-only
//! 贴图编辑模式的输出（ADR 0028，issue #56）：完成 = 把烘焙结果写回贴图（跨线程交主窗口），
//! 以及「完成输出」分派（普通截图 → 复制保存，编辑 → 写回贴图）。
//! 从 `annotate` 拆出，控制单文件规模。

use windows::Win32::Foundation::{GlobalFree, LPARAM, WPARAM};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, PostMessageW};

impl super::Overlay {
    /// 完成输出（ADR 0028）：普通截图 = 复制并关闭；贴图编辑 = 写回贴图并关闭。
    /// `Enter` / `空格` / 选区内双击在编辑模式下走这里。
    pub(super) fn finish_output(&mut self) {
        if self.locked_selection {
            self.on_pin_edit_done();
        } else {
            self.on_copy();
        }
    }

    /// 贴图编辑完成（ADR 0028）：烘焙选区（贴图内容 + 新标注）跨线程交回主窗口写回贴图。
    /// 载荷与贴图同格式：[u32 w][u32 h][i32 x][i32 y][RGBA]；lparam 带目标贴图句柄。
    pub(super) fn on_pin_edit_done(&mut self) {
        let Some(sel) = self.selection else {
            return;
        };
        let Some(cropped) = self.baked_selection(sel) else {
            return;
        };
        let (w, h) = (cropped.width(), cropped.height());
        let px_total = w as usize * h as usize * 4;
        unsafe {
            let Ok(hg) = GlobalAlloc(GMEM_MOVEABLE, 16 + px_total) else {
                crate::app::message_box(
                    None,
                    crate::i18n::OverlayKey::PinEditAllocFailed.text(),
                    MB_OK | MB_ICONERROR,
                );
                return;
            };
            let ptr = GlobalLock(hg);
            if ptr.is_null() {
                let _ = GlobalFree(Some(hg));
                crate::app::message_box(
                    None,
                    crate::i18n::OverlayKey::PinEditLockFailed.text(),
                    MB_OK | MB_ICONERROR,
                );
                return;
            }
            let hp = ptr as *mut u32;
            *hp = w;
            *hp.add(1) = h;
            let sp = hp.add(2) as *mut i32;
            *sp = sel.x;
            *sp.add(1) = sel.y;
            std::ptr::copy_nonoverlapping(cropped.data().as_ptr(), (ptr as *mut u8).add(16), px_total);
            let _ = GlobalUnlock(hg);
            let target = self.pin_edit_target.unwrap_or(0);
            let _ = PostMessageW(
                Some(self.main_hwnd),
                crate::app::WM_PIN_EDIT_DONE,
                WPARAM(hg.0 as usize),
                LPARAM(target as isize),
            );
        }
        self.cancelled = false;
        self.close();
    }
}

/// 大图只缩小编辑预览。将标注映射回原图坐标，避免二次缩放底图。
pub(super) fn bake_full(
    full: &tiny_skia::Pixmap,
    objects: &[crate::editor::Object],
    sel: super::SelRect,
) -> tiny_skia::Pixmap {
    use crate::editor::{Bounds, Kind};
    let mut out = full.clone();
    let from = Bounds {
        x0: sel.x as f32,
        y0: sel.y as f32,
        x1: (sel.x + sel.w) as f32,
        y1: (sel.y + sel.h) as f32,
    };
    let to = Bounds {
        x0: 0.,
        y0: 0.,
        x1: full.width() as f32,
        y1: full.height() as f32,
    };
    let scale = to.x1 / sel.w as f32;
    let mut shapes = objects.to_vec();
    for obj in &mut shapes {
        obj.kind.remap(from, to);
        obj.style.width *= scale;
        match &mut obj.kind {
            Kind::Rect { radius, .. } | Kind::Number { radius, .. } => *radius *= scale,
            Kind::Glow { corner, .. } | Kind::Highlight { corner, .. } => *corner *= scale,
            Kind::Blur { radius, corner, .. } => {
                *radius *= scale;
                *corner *= scale;
            }
            _ => {}
        }
    }
    crate::render::bake_objects(&mut out, &shapes, (0, 0));
    out
}
