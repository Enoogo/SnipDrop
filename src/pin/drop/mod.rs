// SPDX-License-Identifier: GPL-3.0-only
//! Drop 缩略图（OUT-5 / ADR 0062）。后台只处理像素，窗口与 OLE 在托盘线程上运行。

mod drag;
mod layout;
mod window;

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Mutex;
use tiny_skia::Pixmap;
use windows::Win32::Foundation::{HINSTANCE, HWND};
use windows::Win32::UI::WindowsAndMessaging::*;

pub(crate) struct Thumbnail {
    path: PathBuf,
    // 已缩小、转换好通道顺序的自顶向下 DIB。无需再次加载原图。
    bgra: Vec<u8>,
    w: i32,
    h: i32,
}

static PENDING: Mutex<Vec<Thumbnail>> = Mutex::new(Vec::new());
thread_local! {
    static WINDOWS: RefCell<Vec<(HWND,Thumbnail)>>=const {RefCell::new(Vec::new())};
}

impl Thumbnail {
    pub(crate) fn new(image: Pixmap, path: PathBuf, percent: f32) -> Option<Self> {
        let (w, h) = layout::scaled(image.width(), image.height(), percent);
        let scaled = if (w, h) == (image.width(), image.height()) {
            image
        } else {
            super::scale::resample(&image, w, h)?
        };
        let mut bgra = scaled.take();
        for pixel in bgra.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        Some(Self {
            path,
            bgra,
            w: w as i32,
            h: h as i32,
        })
    }

    pub(crate) fn enqueue(self) {
        PENDING.lock().unwrap_or_else(|e| e.into_inner()).push(self);
    }
}

pub(crate) fn report_failure() {
    crate::app::message_box(None, crate::i18n::SettingsKey::DropFailed.text(), MB_ICONERROR | MB_OK);
}

pub(crate) fn receive(instance: HINSTANCE, enabled: bool) {
    let batch = std::mem::take(&mut *PENDING.lock().unwrap_or_else(|e| e.into_inner()));
    if !enabled || batch.is_empty() {
        return;
    }
    for preview in batch {
        if let Ok(hwnd) = window::create(instance) {
            WINDOWS.with_borrow_mut(|list| list.push((hwnd, preview)));
        } else {
            report_failure();
        }
    }
    reflow();
}

fn reflow() {
    let work = crate::app::work_area_at(0, 0);
    // SetWindowPos 和拖放可能重入窗口过程。跨 Win32 调用不持有列表的可变借用。
    let (handles, sizes): (Vec<_>, Vec<_>) =
        WINDOWS.with_borrow(|list| list.iter().map(|(hwnd, p)| (*hwnd, (p.w, p.h))).unzip());
    for (hwnd, r) in handles.into_iter().zip(layout::arrange(work, &sizes)) {
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }
}

pub(crate) fn dismiss_all() {
    let list = WINDOWS.take();
    for (hwnd, _) in list {
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }
}

#[cfg(test)]
pub(crate) fn visible_for_test() -> Vec<(HWND, PathBuf)> {
    WINDOWS.with_borrow(|list| list.iter().map(|(id, p)| (*id, p.path.clone())).collect())
}
