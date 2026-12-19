// SPDX-License-Identifier: GPL-3.0-only
//! OUT-5 · 在编辑期间隐藏缩略图。确认后另存同格式文件，保持原有顺序、大小与位置。
use super::{WINDOWS, file, reflow};
use tiny_skia::Pixmap;
use windows::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{SW_HIDE, ShowWindow},
};

pub(crate) fn contains(hwnd: HWND) -> bool {
    WINDOWS.with_borrow(|list| list.iter().any(|(id, _)| *id == hwnd))
}
fn source(hwnd: HWND) -> Option<(std::path::PathBuf, file::Identity, i32, i32)> {
    WINDOWS.with_borrow(|list| {
        let (_, p) = list.iter().find(|(id, p)| *id == hwnd && p.closing.is_none())?;
        Some((p.path.clone(), p.identity?, p.placed.left, p.placed.top))
    })
}
pub(crate) fn read(hwnd: HWND) -> Option<(i32, i32, u32, u32, Pixmap)> {
    let result = source(hwnd).and_then(|(path, id, x, y)| {
        if file::record(&path) != Some(id) {
            return None;
        }
        let pm = crate::render::image_asset::decode(path.to_str()?)?;
        Some((x, y, pm.width(), pm.height(), pm))
    });
    if result.is_none() {
        super::report_failure()
    }
    result
}
pub(crate) fn visibility(hwnd: HWND, show: bool) -> bool {
    let found = WINDOWS.with_borrow_mut(|list| {
        let Some((_, p)) = list.iter_mut().find(|(id, _)| *id == hwnd) else {
            return false;
        };
        p.editing = !show;
        if show {
            p.frame = None;
        }
        true
    });
    if found {
        if show {
            reflow()
        } else {
            unsafe {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
    }
    found
}
pub(crate) fn apply(hwnd: HWND, pm: Pixmap) {
    let saved = source(hwnd).and_then(|(path, id, _, _)| {
        if file::record(&path) != Some(id) {
            return None;
        }
        let name = format!("{}-edit.{}", path.file_stem()?.to_str()?, path.extension()?.to_str()?);
        let out = crate::output::quick::unique_path(&path.with_file_name(name), crate::settings::ExistingFile::Rename)
            .ok()?;
        crate::output::save_file(&pm, &out).ok()?;
        let identity = file::record(&out)?;
        Some((out, identity))
    });
    if let Some((path, id)) = saved {
        WINDOWS.with_borrow_mut(|list| {
            if let Some((_, p)) = list.iter_mut().find(|(id, _)| *id == hwnd) {
                p.path = path;
                p.identity = Some(id);
                p.image = std::sync::Arc::new(pm);
                p.loaded_full = true;
            }
        });
    } else {
        super::report_failure();
    }
    visibility(hwnd, true);
}
