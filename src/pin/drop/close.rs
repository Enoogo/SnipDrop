// SPDX-License-Identifier: GPL-3.0-only
//! OUT-5：预览窗口的悬停按钮和收起动画。动画按实际经过时间采样，不累计帧误差。
use super::{CONFIG, Frame, WINDOWS, motion};
use std::{sync::Arc, time::Instant};
use tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};
use windows::Win32::Foundation::{HWND, LPARAM, POINT};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

pub(super) const TIMER: usize = 2;
pub(super) struct Closing {
    pub(super) keep: bool,
    start: Instant,
    pos: POINT,
    surface: Arc<Pixmap>,
}

pub(super) fn closing(hwnd: HWND) -> bool {
    WINDOWS.with_borrow(|v| v.iter().any(|(id, p)| *id == hwnd && p.closing.is_some()))
}

pub(super) fn hover(hwnd: HWND, on: bool) {
    let job = WINDOWS.with_borrow_mut(|list| {
        let (_, p) = list.iter_mut().find(|(id, _)| *id == hwnd)?;
        let f = p.frame.as_mut()?;
        if f.hover == on || p.closing.is_some() {
            return None;
        }
        f.hover = on;
        Some((*f, p.image.clone(), f.origin(p.placed)))
    });
    if let Some((frame, img, pos)) = job {
        if on {
            let mut t = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: hwnd,
                ..Default::default()
            };
            unsafe {
                let _ = TrackMouseEvent(&mut t);
            }
        }
        frame.present(hwnd, &img, pos);
    }
}

pub(super) fn pointer(hwnd: HWND, lp: LPARAM, down: bool) {
    let x = lp.0 as i16 as i32;
    let y = (lp.0 >> 16) as i16 as i32;
    let (pressed, hit) = WINDOWS.with_borrow_mut(|list| {
        let Some((_, p)) = list.iter_mut().find(|(id, _)| *id == hwnd) else {
            return (false, false);
        };
        let hit = p.frame.is_some_and(|f| f.hit(x, y));
        (std::mem::replace(&mut p.pressed, down && hit), hit)
    });
    if down && hit {
        unsafe {
            let _ = SetCapture(hwnd);
        }
    } else if down {
        motion::begin(hwnd, lp);
    } else if pressed {
        unsafe {
            let _ = ReleaseCapture();
        }
        if hit {
            request(hwnd);
        }
    }
}

pub(super) fn cancel_press(hwnd: HWND) {
    WINDOWS.with_borrow_mut(|list| {
        if let Some((_, p)) = list.iter_mut().find(|(id, _)| *id == hwnd) {
            p.pressed = false;
        }
    });
}

pub(in crate::pin) fn request(hwnd: HWND) {
    super::slide::cancel(hwnd);
    let cfg = CONFIG.get();
    let ready = cfg.animate_close
        && WINDOWS.with_borrow_mut(|list| {
            let Some((_, p)) = list.iter_mut().find(|(id, _)| *id == hwnd) else {
                return false;
            };
            let Some(mut frame) = p.frame else { return false };
            frame.hover = false;
            let Some(pm) = frame.surface(&p.image) else {
                return false;
            };
            p.closing = Some(Closing {
                keep: cfg.keep_files,
                start: Instant::now(),
                pos: frame.origin(p.placed),
                surface: Arc::new(pm),
            });
            true
        });
    if !ready || unsafe { SetTimer(Some(hwnd), TIMER, 10, None) } == 0 {
        super::dismiss(Some(hwnd), cfg.keep_files);
    }
}

fn sample(t: f32) -> (f32, u8) {
    let t = t.clamp(0., 1.);
    let scale = 1. - t * t * (3. - 2. * t);
    (scale, (255. * (1. - t * t)) as u8)
}

pub(super) fn tick(hwnd: HWND) {
    let job = WINDOWS.with_borrow(|list| {
        let (_, p) = list.iter().find(|(id, _)| *id == hwnd)?;
        let c = p.closing.as_ref()?;
        Some((c.start.elapsed().as_secs_f32() / 0.19, c.pos, c.surface.clone(), c.keep))
    });
    let Some((t, mut pos, src, keep)) = job else { return };
    let (scale, alpha) = sample(t);
    let w = ((src.width() as f32 * scale).round() as u32).max(1);
    let h = ((src.height() as f32 * scale).round() as u32).max(1);
    if t < 1.
        && let Some(mut dst) = Pixmap::new(w, h)
    {
        pos.x += ((src.width() - w) / 2) as i32;
        pos.y += ((src.height() - h) / 2) as i32;
        let tr = Transform::from_scale(w as f32 / src.width() as f32, h as f32 / src.height() as f32);
        let paint = PixmapPaint {
            quality: FilterQuality::Bilinear,
            ..Default::default()
        };
        dst.draw_pixmap(0, 0, src.as_ref().as_ref(), &paint, tr, None);
        if Frame::upload(hwnd, &dst, pos, alpha) {
            return;
        }
    }
    unsafe {
        let _ = KillTimer(Some(hwnd), TIMER);
    }
    super::dismiss(Some(hwnd), keep);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shrink_and_fade_are_monotonic() {
        assert_eq!(sample(0.), (1., 255));
        assert_eq!(sample(1.2), (0., 0));
        for i in 1..=100 {
            let (s, a) = sample(i as f32 / 100.);
            let (prev, opacity) = sample((i - 1) as f32 / 100.);
            assert!(s < prev && a <= opacity);
        }
    }
}
