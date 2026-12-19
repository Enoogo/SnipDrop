// SPDX-License-Identifier: GPL-3.0-only
//! 双阶段拖动（OUT-5 / ADR 0063）。仅拖动期间计时。达到条件后才创建文件数据对象。
use super::{CONFIG, WINDOWS};
use std::cell::Cell;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    DragDetect, GetAsyncKeyState, GetCapture, ReleaseCapture, SetCapture, VK_ESCAPE, VK_LBUTTON, VK_RBUTTON,
};
use windows::Win32::UI::WindowsAndMessaging::*;

pub(super) const TIMER: usize = 1;

#[derive(Clone, Copy)]
struct Dwell {
    center: POINT,
    since: Instant,
    radius: u16,
    delay: Duration,
}

impl Dwell {
    fn ready(&mut self, pt: POINT, now: Instant) -> bool {
        let dx = pt.x as f64 - self.center.x as f64;
        let dy = pt.y as f64 - self.center.y as f64;
        if dx * dx + dy * dy >= (self.radius as f64).powi(2) {
            self.center = pt;
            self.since = now;
        }
        now.duration_since(self.since) > self.delay
    }
}

#[derive(Clone, Copy)]
struct Motion {
    hwnd: HWND,
    start: POINT,
    origin: RECT,
    point: POINT,
    dwell: Dwell,
    ole: bool,
    cancel: bool,
    dismiss: Option<bool>,
}

thread_local! {static DRAG:Cell<Option<Motion>>=const{Cell::new(None)};}

pub(super) fn active(hwnd: HWND) -> bool {
    DRAG.get().is_some_and(|m| m.hwnd == hwnd)
}

/// 清空键可能在 OLE 嵌套消息循环中触发，必须等投放结果确定后才能清理原文件。
pub(super) fn defer(hwnd: HWND, keep: bool) -> bool {
    if let Some(mut m) = DRAG.get()
        && m.hwnd == hwnd
    {
        m.dismiss = Some(keep);
        DRAG.set(Some(m));
        return true;
    }
    false
}

pub(super) fn begin(hwnd: HWND, lp: LPARAM) {
    if DRAG.get().is_some() {
        return;
    }
    let mut start = POINT {
        x: lp.0 as i16 as i32,
        y: (lp.0 >> 16) as i16 as i32,
    };
    let mut origin = RECT::default();
    unsafe {
        if !ClientToScreen(hwnd, &mut start).as_bool() {
            return;
        }
        if !DragDetect(hwnd, start).as_bool() {
            if !pressed() && GetAsyncKeyState(VK_ESCAPE.0 as i32) >= 0 {
                super::actions::menu(hwnd);
            }
            return;
        }
        super::close::hover(hwnd, false);
        if GetWindowRect(hwnd, &mut origin).is_err() || SetTimer(Some(hwnd), TIMER, 10, None) == 0 {
            return;
        }
    }
    let cfg = CONFIG.get();
    let mut point = start;
    unsafe {
        let _ = GetCursorPos(&mut point);
    }
    let dwell = Dwell {
        center: point,
        since: Instant::now(),
        radius: cfg.dwell_radius,
        delay: Duration::from_millis(cfg.dwell_ms.into()),
    };
    DRAG.set(Some(Motion {
        hwnd,
        start,
        origin,
        point: start,
        dwell,
        ole: false,
        cancel: false,
        dismiss: None,
    }));
    unsafe {
        let _ = SetCapture(hwnd);
        // 透明命中让鼠标下方的应用接收 OLE。移动中窗口保持最上层。
        let style = GetWindowLongW(hwnd, GWL_EXSTYLE);
        SetWindowLongW(hwnd, GWL_EXSTYLE, style | WS_EX_TRANSPARENT.0 as i32);
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
    tick(hwnd);
}

fn follow(mut m: Motion, escape: bool) -> bool {
    let mut point = m.point;
    if escape || m.dismiss.is_some() || unsafe { GetCursorPos(&mut point) }.is_err() {
        m.cancel = true;
        DRAG.set(Some(m));
        return false;
    }
    let changed = point != m.point;
    m.point = point;
    let ready = m.dwell.ready(point, Instant::now());
    DRAG.set(Some(m));
    if !changed {
        return ready;
    }
    super::repel::push(m.hwnd, point.x - m.start.x, point.y - m.start.y);
    unsafe {
        let _ = SetWindowPos(
            m.hwnd,
            None,
            m.origin.left + point.x - m.start.x,
            m.origin.top + point.y - m.start.y,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
    ready
}

pub(super) fn continue_ole(escape: bool) -> bool {
    DRAG.get().is_some_and(|m| m.ole && follow(m, escape))
}

fn pressed() -> bool {
    unsafe {
        let button = if GetSystemMetrics(SM_SWAPBUTTON) != 0 {
            VK_RBUTTON
        } else {
            VK_LBUTTON
        };
        GetAsyncKeyState(button.0 as i32) < 0
    }
}

fn release(hwnd: HWND) {
    unsafe {
        if GetCapture() == hwnd {
            let _ = ReleaseCapture();
        }
    }
}

pub(super) fn tick(hwnd: HWND) {
    let Some(m) = DRAG.get().filter(|m| m.hwnd == hwnd && !m.ole) else {
        return;
    };
    let ready = follow(m, unsafe { GetAsyncKeyState(VK_ESCAPE.0 as i32) < 0 });
    let Some(mut m) = DRAG.get() else { return };
    if m.cancel || !pressed() {
        finish(false);
        return;
    }
    if !ready {
        return;
    }
    let source = WINDOWS.with_borrow(|list| {
        list.iter()
            .find(|(id, _)| *id == hwnd)
            .map(|(_, p)| (p.path.clone(), p.identity))
    });
    let Some((path, identity)) = source else {
        finish(false);
        return;
    };
    // 文件已被外部修改或替换时，不能把另一份文件投放给目标。
    if identity.is_none() || super::file::record(&path) != identity {
        finish(false);
        super::report_failure();
        return;
    }
    m.ole = true;
    DRAG.set(Some(m));
    release(hwnd);
    let copy = super::actions::copy_held();
    let result = super::drag::send(&path, copy);
    let Some(mut m) = DRAG.get() else { return };
    m.ole = false;
    DRAG.set(Some(m));
    match result {
        Ok(true) if copy && m.dismiss.is_none() => {
            m.cancel = true;
            DRAG.set(Some(m));
            finish(false);
        }
        Ok(true) => finish(true),
        Ok(false) if pressed() && !m.cancel && m.dismiss.is_none() => {
            // 鼠标已经越界，OLE 已取消。继续跟随并从新锚点计时。
            unsafe {
                let _ = SetCapture(hwnd);
            }
            m.dwell.since = Instant::now();
            DRAG.set(Some(m));
        }
        Ok(false) => finish(false),
        Err(_) => {
            finish(false);
            super::report_failure();
        }
    }
}

fn finish(accepted: bool) {
    let Some(m) = DRAG.take() else { return };
    let hwnd = m.hwnd;
    release(hwnd);
    unsafe {
        let _ = KillTimer(Some(hwnd), TIMER);
        let style = GetWindowLongW(hwnd, GWL_EXSTYLE);
        SetWindowLongW(hwnd, GWL_EXSTYLE, style & !(WS_EX_TRANSPARENT.0 as i32));
    }
    if !accepted && m.dismiss.is_some() && CONFIG.get().animate_close {
        super::close::request(hwnd);
    } else if accepted || m.dismiss.is_some() {
        super::dismiss(Some(hwnd), accepted || m.dismiss == Some(true));
    } else if m.cancel {
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                None,
                m.origin.left,
                m.origin.top,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        super::reflow();
    } else {
        super::moved(hwnd, m.point.x - m.start.x, m.point.y - m.start.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "invokes the OLE callback with a test window and synthetic button states"]
    fn drop_source_rechecks_dwell_on_release_and_honors_escape() {
        use windows::Win32::Foundation::{DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, S_OK};
        use windows::Win32::System::{
            LibraryLoader::GetModuleHandleW,
            Ole::IDropSource,
            SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS},
        };
        let source: IDropSource = super::super::drag::Source(false).into();
        let instance = unsafe { GetModuleHandleW(None) }.unwrap().into();
        let hwnd = super::super::window::create(instance).unwrap();
        let mut point = POINT::default();
        unsafe {
            GetCursorPos(&mut point).unwrap();
        }
        let mut m = Motion {
            hwnd,
            start: point,
            origin: RECT::default(),
            point,
            dwell: Dwell {
                center: point,
                since: Instant::now() - Duration::from_secs(2),
                radius: u16::MAX,
                delay: Duration::from_secs(1),
            },
            ole: true,
            cancel: false,
            dismiss: None,
        };
        DRAG.set(Some(m));
        let up = MODIFIERKEYS_FLAGS(0);
        unsafe {
            assert_eq!(source.QueryContinueDrag(false, MK_LBUTTON), S_OK);
            assert_eq!(source.QueryContinueDrag(false, up), DRAGDROP_S_DROP);
            assert_eq!(source.QueryContinueDrag(true, MK_LBUTTON), DRAGDROP_S_CANCEL);
            assert!(DRAG.get().unwrap().cancel);
            m.dwell.center.x += 100_000;
            DRAG.set(Some(m));
            assert_eq!(source.QueryContinueDrag(false, up), DRAGDROP_S_CANCEL);
            assert!(!DRAG.get().unwrap().cancel);
            assert!(defer(hwnd, false));
            assert_eq!(source.QueryContinueDrag(false, MK_LBUTTON), DRAGDROP_S_CANCEL);
            DRAG.take();
            DestroyWindow(hwnd).unwrap();
        }
    }

    #[test]
    fn requires_continuous_time_strictly_inside_circle() {
        let since = Instant::now();
        let at = |ms| since + Duration::from_millis(ms);
        let mut d = Dwell {
            center: POINT { x: -10, y: 10 },
            since,
            radius: 5,
            delay: Duration::from_millis(500),
        };
        let near = POINT { x: -8, y: 13 };
        assert!(!d.ready(near, at(10)));
        assert!(!d.ready(near, at(500)));
        assert!(d.ready(near, at(501)));
        let edge = POINT { x: -7, y: 14 };
        assert!(!d.ready(edge, at(520)));
        assert!(!d.ready(edge, at(900)));
        assert!(d.ready(edge, at(1021)));
        assert!(!d.ready(POINT { x: 100, y: 200 }, at(1030)));
    }
}
