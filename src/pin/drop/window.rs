// SPDX-License-Identifier: GPL-3.0-only
//! 置顶缩略图（OUT-5）。不激活窗口，不抢走接收应用的键盘焦点。

use super::{WINDOWS, close, motion};
const WM_MOUSELEAVE: u32 = 0x02a3;
use windows::Win32::Foundation::{ERROR_CLASS_ALREADY_EXISTS, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, Result, w};

const CLASS: PCWSTR = w!("snipdrop.thumbnail");

pub(super) fn create(instance: HINSTANCE) -> Result<HWND> {
    unsafe {
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wndproc),
            hInstance: instance,
            hCursor: LoadCursorW(None, IDC_HAND)?,
            lpszClassName: CLASS,
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
            return Err(windows::core::Error::from_thread());
        }
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
            CLASS,
            w!("SnipDrop"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(instance),
            None,
        )?;
        // 连续截图时尽量避免把前一张的缩略图再截进去。
        super::super::border::capture(hwnd, super::CONFIG.get().capturable);
        Ok(hwnd)
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER if wp.0 == super::slide::TIMER => super::slide::tick(hwnd),
        WM_NCHITTEST if super::slide::active(hwnd) => return LRESULT(HTTRANSPARENT as isize),
        WM_TIMER if wp.0 == close::TIMER => close::tick(hwnd),
        WM_MOUSEWHEEL if !motion::active(hwnd) && !close::closing(hwnd) => {
            super::actions::wheel(hwnd, (wp.0 >> 16) as i16, lp)
        }
        WM_NCHITTEST if close::closing(hwnd) => return LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEMOVE | WM_MOUSELEAVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONUP if close::closing(hwnd) => {}
        WM_NCHITTEST => {
            let x = lp.0 as i16 as i32;
            let y = (lp.0 >> 16) as i16 as i32;
            if motion::active(hwnd)
                || WINDOWS.with_borrow(|list| {
                    list.iter().any(|(id, p)| {
                        let r = p.placed;
                        *id == hwnd
                            && !p.frame.is_some_and(|f| {
                                let pos = f.origin(r);
                                f.hover_area(x - pos.x, y - pos.y)
                            })
                            && (x < r.left || x >= r.right || y < r.top || y >= r.bottom)
                    })
                })
            {
                return LRESULT(HTTRANSPARENT as isize);
            }
            return LRESULT(HTCLIENT as isize);
        }
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_LBUTTONDOWN => close::pointer(hwnd, lp, true),
        WM_TIMER if wp.0 == motion::TIMER => motion::tick(hwnd),
        WM_MOUSEMOVE | WM_LBUTTONUP if motion::active(hwnd) => motion::tick(hwnd),
        WM_LBUTTONUP => close::pointer(hwnd, lp, false),
        WM_CAPTURECHANGED => close::cancel_press(hwnd),
        WM_MOUSEMOVE => close::hover(hwnd, true),
        WM_MOUSELEAVE => close::hover(hwnd, false),
        WM_RBUTTONUP if !motion::active(hwnd) => super::actions::menu(hwnd),
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE => super::reflow(),
        WM_DESTROY => {
            super::slide::cancel(hwnd);
            let removed = WINDOWS.with_borrow_mut(|list| {
                let n = list.len();
                list.retain(|(id, _)| *id != hwnd);
                list.len() != n
            });
            if removed {
                super::reflow();
            }
        }
        _ => return unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
    LRESULT(0)
}
