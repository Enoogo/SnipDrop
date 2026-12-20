// SPDX-License-Identifier: GPL-3.0-only
//! OUT-5 截图滑向缩略图。源图只转一次 BGRA，动画复用 DIB，按实际时间计算进度。
use super::{CONFIG, WINDOWS};
use std::{cell::RefCell, time::Instant};
use windows::Win32::{
    Foundation::{COLORREF, HWND, POINT, RECT, SIZE},
    Graphics::Gdi::*,
    UI::WindowsAndMessaging::*,
};
pub(super) const TIMER: usize = 3;
pub(super) struct Slide {
    from: RECT,
    image: tiny_skia::Pixmap,
}
impl Slide {
    pub(super) fn new((left, top): (i32, i32), mut image: tiny_skia::Pixmap) -> Self {
        for px in image.data_mut().chunks_exact_mut(4) {
            px.swap(0, 2)
        }
        Self {
            from: RECT {
                left,
                top,
                right: left + image.width() as i32,
                bottom: top + image.height() as i32,
            },
            image,
        }
    }
}
struct Animation {
    hwnd: HWND,
    source: Slide,
    to: RECT,
    start: Instant,
    dc: HDC,
    bmp: HBITMAP,
    bits: *mut u8,
    stride: usize,
    radius: i32,
}
thread_local! {static SLIDES:RefCell<Vec<Animation>>=const{RefCell::new(Vec::new())};}
impl Drop for Animation {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteDC(self.dc);
            let _ = DeleteObject(self.bmp.into());
        }
    }
}
pub(super) fn active(hwnd: HWND) -> bool {
    SLIDES.with_borrow(|v| v.iter().any(|s| s.hwnd == hwnd))
}
pub(super) fn cancel(hwnd: HWND) {
    unsafe {
        let _ = KillTimer(Some(hwnd), TIMER);
    }
    SLIDES.with_borrow_mut(|v| v.retain(|s| s.hwnd != hwnd));
}
pub(super) fn start(hwnd: HWND) -> bool {
    cancel(hwnd);
    let job = WINDOWS.with_borrow_mut(|list| {
        let (_, p) = list.iter_mut().find(|(id, _)| *id == hwnd)?;
        Some((p.launch.take()?, p.placed))
    });
    let Some((source, to)) = job else { return false };
    let cfg = CONFIG.get();
    if !cfg.animate_slide {
        return false;
    }
    let from = source.from;
    let w = (from.right - from.left).max(to.right - to.left);
    let h = (from.bottom - from.top).max(to.bottom - to.top);
    let Ok((dc, bmp, bits)) = (unsafe { super::super::dib::create_dib(w as u32, h as u32) }) else {
        return false;
    };
    let radius = if cfg.rounded {
        i32::from(cfg.radius).min((to.right - to.left).min(to.bottom - to.top) / 2)
    } else {
        0
    };
    let s = Animation {
        hwnd,
        source,
        to,
        dc,
        bmp,
        bits,
        stride: w as usize,
        radius,
        start: Instant::now(),
    };
    if !s.draw(0.) || unsafe { SetTimer(Some(hwnd), TIMER, 10, None) } == 0 {
        return false;
    }
    SLIDES.with_borrow_mut(|v| v.push(s));
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    true
}
fn interpolate(a: RECT, b: RECT, t: f32) -> RECT {
    let lerp = |x: i32, y: i32| x + ((y - x) as f32 * t).round() as i32;
    let left = lerp(a.left, b.left);
    let top = lerp(a.top, b.top);
    RECT {
        left,
        top,
        right: left + lerp(a.right - a.left, b.right - b.left),
        bottom: top + lerp(a.bottom - a.top, b.bottom - b.top),
    }
}
impl Animation {
    fn draw(&self, k: f32) -> bool {
        let r = interpolate(self.source.from, self.to, k);
        let w = (r.right - r.left) as usize;
        let h = (r.bottom - r.top) as usize;
        let sw = self.source.image.width() as usize;
        let sh = self.source.image.height() as usize;
        // 插值后的宽高不超过两端尺寸最大值。DIB 按最大宽度分配，行跨度固定。
        let dst = unsafe { std::slice::from_raw_parts_mut(self.bits.cast::<[u8; 4]>(), self.stride * h) };
        let src = self.source.image.data().as_chunks::<4>().0;
        let columns: Vec<_> = (0..w).map(|x| x * sw / w).collect();
        for y in 0..h {
            let row = &src[y * sh / h * sw..];
            let out = &mut dst[y * self.stride..][..w];
            if w == sw {
                out.copy_from_slice(&row[..sw]);
                continue;
            }
            for (d, &x) in out.iter_mut().zip(&columns) {
                *d = row[x];
            }
        }
        let radius = ((self.radius as f32 * k).round() as usize).min(w.min(h) / 2);
        for y in 0..radius {
            for x in 0..radius {
                let dist = ((radius - x) as f32 - 0.5).hypot((radius - y) as f32 - 0.5);
                let coverage = (radius as f32 + 0.5 - dist).clamp(0., 1.);
                if coverage >= 1. {
                    break;
                }
                for iy in [y, h - y - 1] {
                    for ix in [x, w - x - 1] {
                        for c in &mut dst[iy * self.stride + ix] {
                            *c = (*c as f32 * coverage) as u8;
                        }
                    }
                }
            }
        }
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
            BlendFlags: 0,
        };
        unsafe {
            UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&POINT { x: r.left, y: r.top }),
                Some(&SIZE {
                    cx: w as i32,
                    cy: h as i32,
                }),
                Some(self.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
            .is_ok()
        }
    }
}
pub(super) fn tick(hwnd: HWND) {
    let Some(s) = SLIDES.with_borrow_mut(|v| v.iter().position(|s| s.hwnd == hwnd).map(|i| v.swap_remove(i))) else {
        return;
    };
    let t = s.start.elapsed().as_secs_f32() / 0.205;
    if t < 1. && CONFIG.get().animate_slide && s.draw(1. - (1. - t).powi(3)) {
        SLIDES.with_borrow_mut(|v| v.push(s));
        return;
    }
    cancel(hwnd);
    WINDOWS.with_borrow_mut(|v| {
        if let Some((_, p)) = v.iter_mut().find(|(id, _)| *id == hwnd) {
            p.frame = None;
        }
    });
    super::reflow();
}
