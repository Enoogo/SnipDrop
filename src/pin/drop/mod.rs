// SPDX-License-Identifier: GPL-3.0-only
//! Drop 预览及生命周期（OUT-5 / ADR 0063）。所有 HWND 与拖放都归托盘线程。
pub(super) mod actions;
pub(super) mod close;
pub(crate) use actions::preferences;
mod drag;
pub(crate) mod edit;
mod file;
mod frame;
#[cfg(test)]
mod integration;
mod layout;
mod motion;
mod repel;
mod slide;
mod window;

use crate::settings::DropConfig;
use frame::Frame;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tiny_skia::Pixmap;
use windows::Win32::Foundation::{HINSTANCE, HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::*;

pub(crate) struct Thumbnail {
    path: PathBuf,
    identity: Option<file::Identity>,
    image: Arc<Pixmap>,
    loaded_full: bool,
    launch: Option<slide::Slide>,
    size: (i32, i32),
    manual: Option<RECT>,
    pushed: bool,
    placed: RECT,
    frame: Option<Frame>,
    pressed: bool,
    editing: bool,
    closing: Option<close::Closing>,
}

static PENDING: Mutex<Vec<Thumbnail>> = Mutex::new(Vec::new());
thread_local! {
    static WINDOWS: RefCell<Vec<(HWND,Thumbnail)>>=const {RefCell::new(Vec::new())};
    static CONFIG: Cell<DropConfig>=Cell::new(DropConfig::default());
}

impl Thumbnail {
    #[cfg(test)]
    pub(crate) fn new(image: Pixmap, path: PathBuf, cfg: DropConfig) -> Option<Self> {
        Self::from_selection(image, path, cfg, None)
    }
    pub(crate) fn from_selection(
        image: Pixmap,
        path: PathBuf,
        cfg: DropConfig,
        origin: Option<(i32, i32)>,
    ) -> Option<Self> {
        let identity = file::record(&path);
        let (w, h) = layout::scaled(image.width(), image.height(), cfg);
        let loaded_full = w >= image.width() && h >= image.height();
        let origin = origin.filter(|_| cfg.animate_slide);
        let (scaled, launch) = if loaded_full {
            let launch = origin.map(|p| slide::Slide::new(p, image.clone()));
            (image, launch)
        } else {
            let scaled = super::scale::resample(&image, w, h)?;
            (scaled, origin.map(|p| slide::Slide::new(p, image)))
        };
        Some(Self {
            path,
            identity,
            image: Arc::new(scaled),
            loaded_full,
            launch,
            size: (w as i32, h as i32),
            manual: None,
            pushed: false,
            placed: RECT::default(),
            frame: None,
            pressed: false,
            editing: false,
            closing: None,
        })
    }

    pub(crate) fn enqueue(self) {
        PENDING.lock().unwrap_or_else(|e| e.into_inner()).push(self);
    }
}

pub(crate) fn report_failure() {
    crate::app::message_box(None, crate::i18n::SettingsKey::DropFailed.text(), MB_ICONERROR | MB_OK);
}

pub(crate) fn receive(instance: HINSTANCE, cfg: DropConfig) {
    let batch = std::mem::take(&mut *PENDING.lock().unwrap_or_else(|e| e.into_inner()));
    if !cfg.enabled || batch.is_empty() {
        return;
    }
    CONFIG.set(cfg);
    for preview in batch {
        if let Ok(hwnd) = window::create(instance) {
            WINDOWS.with_borrow_mut(|list| list.push((hwnd, preview)));
        } else {
            report_failure();
        }
    }
    reflow();
}

pub(crate) fn configure(cfg: DropConfig) {
    CONFIG.set(cfg);
    let ids = WINDOWS.with_borrow(|v| v.iter().map(|(id, _)| *id).collect::<Vec<_>>());
    for hwnd in ids {
        super::border::capture(hwnd, cfg.capturable)
    }
    if !cfg.enabled {
        dismiss_all();
    } else {
        reflow();
    }
}

fn reflow() {
    reflow_after(None);
}

fn reflow_after(priority: Option<HWND>) {
    let cfg = CONFIG.get();
    let work = crate::app::work_area_at(0, 0);
    // 手动放置的图不参与排版。移除或新建预览时，已拖动的图保持大小、位置和层次。
    let jobs = WINDOWS.with_borrow_mut(|list| {
        let sizes: Vec<_> = list
            .iter()
            .filter(|(_, p)| p.manual.is_none())
            .map(|(_, p)| p.size)
            .collect();
        let mut auto = layout::arrange(work, &sizes, cfg).into_iter();
        let mut rects: Vec<_> = list
            .iter()
            .map(|(_, p)| p.manual.unwrap_or_else(|| auto.next().unwrap()))
            .collect();
        if !cfg.allow_overlap && sizes.len() != list.len() {
            let original = rects.clone();
            if !repel::settle(list, &mut rects, priority, cfg.spacing()) {
                rects = original;
                if !repel::settle(list, &mut rects, priority, 0) {
                    // 完全没有空间时才整体缩排。
                    let sizes: Vec<_> = list.iter().map(|(_, p)| p.size).collect();
                    rects = layout::arrange(work, &sizes, cfg);
                }
            }
        }
        list.iter_mut()
            .zip(rects)
            .filter_map(|((hwnd, p), r)| {
                if p.editing || motion::active(*hwnd) || p.closing.is_some() {
                    return None;
                }
                p.pushed = false;
                if p.manual.is_some() {
                    p.manual = Some(r);
                }
                let mut frame = Frame::new(r, cfg);
                frame.hover = p.frame.is_some_and(|f| f.hover);
                let redraw = p.frame != Some(frame) || (p.placed != r && slide::active(*hwnd));
                if !redraw && p.placed == r {
                    return None;
                }
                p.placed = r;
                p.frame = Some(frame);
                Some((*hwnd, frame, frame.origin(r), redraw.then(|| p.image.clone())))
            })
            .collect::<Vec<_>>()
    });
    // Win32 可能重入，不跨窗口调用借用 WINDOWS。
    for (hwnd, frame, pos, image) in jobs {
        if slide::start(hwnd) {
            continue;
        }
        if let Some(img) = image
            && !frame.present(hwnd, &img, pos)
        {
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            report_failure();
            continue;
        }
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                None,
                pos.x,
                pos.y,
                0,
                0,
                SWP_NOZORDER | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }
}

fn moved(hwnd: HWND, dx: i32, dy: i32) {
    WINDOWS.with_borrow_mut(|list| {
        for (_, p) in list.iter_mut().filter(|(_, p)| p.pushed) {
            p.manual = Some(p.placed);
        }
        if let Some((_, p)) = list.iter_mut().find(|(id, _)| *id == hwnd) {
            let r = p.placed;
            let next = RECT {
                left: r.left + dx,
                right: r.right + dx,
                top: r.top + dy,
                bottom: r.bottom + dy,
            };
            p.manual = Some(next);
        }
    });
    reflow_after(Some(hwnd));
}

pub(crate) fn dismiss_all() {
    dismiss(None, true);
}

pub(crate) fn clear() {
    let cfg = CONFIG.get();
    if !cfg.animate_close {
        dismiss(None, cfg.keep_files);
        return;
    }
    let ids = WINDOWS.with_borrow(|list| {
        list.iter()
            .filter_map(|(hwnd, p)| p.closing.is_none().then_some(*hwnd))
            .collect::<Vec<_>>()
    });
    for hwnd in ids {
        if !motion::defer(hwnd, cfg.keep_files) {
            close::request(hwnd);
        }
    }
}

fn dismiss(target: Option<HWND>, keep: bool) {
    let batch = WINDOWS.with_borrow_mut(|list| {
        list.extract_if(.., |(hwnd, _)| {
            target.is_none_or(|t| t == *hwnd) && !motion::defer(*hwnd, keep)
        })
        .collect::<Vec<_>>()
    });
    let mut failed = Vec::new();
    for (hwnd, p) in batch {
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
        let keep = p.closing.map_or(keep, |c| c.keep);
        if !keep && !file::remove(&p.path, p.identity.as_ref()) {
            failed.push(p.path.display().to_string());
        }
    }
    reflow();
    if !failed.is_empty() {
        let msg = format!(
            "{}\n{}",
            crate::i18n::SettingsKey::DropDeleteFailed.text(),
            failed.join("\n")
        );
        crate::app::message_box(None, &msg, MB_ICONWARNING | MB_OK);
    }
}

#[cfg(test)]
pub(crate) fn visible_for_test() -> Vec<(HWND, PathBuf)> {
    WINDOWS.with_borrow(|list| list.iter().map(|(id, p)| (*id, p.path.clone())).collect())
}

#[cfg(test)]
pub(crate) fn sliding_for_test(hwnd: HWND) -> bool {
    slide::active(hwnd)
}
