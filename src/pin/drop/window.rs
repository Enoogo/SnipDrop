// SPDX-License-Identifier: GPL-3.0-only
//! 置顶缩略图（OUT-5）。不激活窗口，不抢走接收应用的键盘焦点。

use super::WINDOWS;
use windows::Win32::Foundation::{
    COLORREF, ERROR_CLASS_ALREADY_EXISTS, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::DragDetect;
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
        if let Err(e) = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA) {
            let _ = DestroyWindow(hwnd);
            return Err(e);
        }
        // 连续截图时尽量避免把前一张的缩略图再截进去。
        let _ = SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);
        Ok(hwnd)
    }
}

fn paint(hwnd: HWND) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(hwnd, &mut ps);
        let mut rect = RECT::default();
        let _ = GetClientRect(hwnd, &mut rect);
        WINDOWS.with_borrow(|list| {
            if let Some((_, p)) = list.iter().find(|(id, _)| *id == hwnd) {
                let info = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: p.w,
                        biHeight: -p.h,
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: BI_RGB.0,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                StretchDIBits(
                    dc,
                    0,
                    0,
                    rect.right,
                    rect.bottom,
                    0,
                    0,
                    p.w,
                    p.h,
                    Some(p.bgra.as_ptr().cast()),
                    &info,
                    DIB_RGB_COLORS,
                    SRCCOPY,
                );
            }
        });
        let _ = EndPaint(hwnd, &ps);
    }
}

fn begin_drag(hwnd: HWND, lparam: LPARAM) {
    let mut pt = POINT {
        x: lparam.0 as i16 as i32,
        y: (lparam.0 >> 16) as i16 as i32,
    };
    unsafe {
        if !ClientToScreen(hwnd, &mut pt).as_bool() || !DragDetect(hwnd, pt).as_bool() {
            return;
        }
    }
    let path = WINDOWS.with_borrow(|list| list.iter().find(|(id, _)| *id == hwnd).map(|(_, p)| p.path.clone()));
    let Some(path) = path else {
        return;
    };
    match super::drag::send(hwnd, &path) {
        Ok(true) => unsafe {
            let _ = DestroyWindow(hwnd);
        },
        Ok(false) => {}
        Err(_) => super::report_failure(),
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_PAINT => paint(hwnd),
        WM_ERASEBKGND => return LRESULT(1),
        WM_LBUTTONDOWN => begin_drag(hwnd, lp),
        WM_RBUTTONUP => unsafe {
            let _ = DestroyWindow(hwnd);
        },
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE => super::reflow(),
        WM_DESTROY => {
            WINDOWS.with_borrow_mut(|list| list.retain(|(id, _)| *id != hwnd));
            super::reflow();
        }
        _ => return unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
    LRESULT(0)
}
