// SPDX-License-Identifier: GPL-3.0-only
//! 贴图窗口（PIN-3/4）：分层置顶窗口、像素上屏、缩放/透明度状态。
//! 消息分发与交互在 `wndproc` 子模块。

use tiny_skia::Pixmap;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION, DeleteDC, DeleteObject, HBITMAP, HDC};
use windows::Win32::UI::Input::Ime::{HIMC, ImmAssociateContext};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use super::border;
use super::dib::create_dib;
use super::scale;

const WINDOW_CLASS: PCWSTR = w!("snipdrop.pin");
const ALPHA_MIN: u8 = 12;
/// 滚轮/透明度单步（wndproc 与测试共用）。
pub(super) const ALPHA_STEP: i32 = 24;

/// 单个贴图：原始图 + 当前缩放/透明度 + 上屏 DIB。
pub(super) struct PinWindow {
    /// 创建时的窗口位置与原始内容尺寸。
    pub(super) home: (i32, i32, u32, u32),
    /// 当前缩放结果（premultiplied，透明度叠加时复用）。
    pub(super) scaled: Pixmap,
    /// 干净内容图（premultiplied，无边框扩展）：边框开关时重新烘焙用。
    pub(super) raw: Pixmap,
    /// 窗口透明度 0-255（先缩放后叠加，独立于像素通道）。
    alpha: u8,
    /// 内容区在 scaled 中的四周偏移（边框扩展；0 = 无边框）。
    pub(super) pad: u32,
    hwnd: HWND,
    mem_dc: HDC,
    dib_bmp: HBITMAP,
    dib_bits: *mut u8,
    dib_w: u32,
    dib_h: u32,
    /// 拖动状态（wndproc 读写）。
    pub(super) dragging: bool,
    /// 按下时光标位置 / 窗口左上角（拖动增量）。
    pub(super) drag_cursor: (i32, i32),
    pub(super) win_origin: (i32, i32),
}

impl Drop for PinWindow {
    fn drop(&mut self) {
        unsafe {
            if !self.mem_dc.0.is_null() {
                let _ = DeleteDC(self.mem_dc);
            }
            if !self.dib_bmp.0.is_null() {
                let _ = DeleteObject(self.dib_bmp.into());
            }
        }
    }
}

/// 注册窗口类并创建贴图窗口（必须在主线程）。
pub(super) fn spawn(
    mut pixmap: Pixmap,
    hinstance: HINSTANCE,
    x: i32,
    y: i32,
    show_border: bool,
) -> Result<HWND, String> {
    unsafe {
        // 入库：straight → premultiplied；随后按设置烘焙边框（扩大原图）
        let data = scale::premultiply_rgba(pixmap.data());
        let Some(in_size) = tiny_skia::IntSize::from_wh(pixmap.width(), pixmap.height()) else {
            return Err(crate::i18n::OverlayKey::ErrorPinSize.text().into());
        };
        let premul = Pixmap::from_vec(data, in_size).ok_or_else(|| crate::i18n::OverlayKey::ErrorPinSize.text())?;
        let pad = if show_border { border::pad() } else { 0 };
        let raw = premul;
        let framed = border::with_border(&raw, show_border)
            .ok_or_else(|| crate::i18n::OverlayKey::ErrorPinBorderFailed.text())?;
        pixmap = framed;

        let wc = WNDCLASSW {
            // CS_DBLCLKS：双击关闭（PIN-4）
            style: CS_DBLCLKS,
            lpfnWndProc: Some(super::wndproc::wndproc),
            hInstance: hinstance,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: WINDOW_CLASS,
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 && windows::Win32::Foundation::GetLastError().0 != 1410 {
            return Err(crate::i18n::OverlayKey::ErrorPinWindowClass.text().into());
        }
        let hwnd = CreateWindowExW(
            // WS_EX_LAYERED：UpdateLayeredWindow 提交带 alpha 的像素（PNG 透明区域透出桌面）
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            WINDOW_CLASS,
            w!("snipdrop.pin"),
            WS_POPUP,
            x,
            y,
            pixmap.width() as i32,
            pixmap.height() as i32,
            None,
            None,
            Some(hinstance),
            None,
        )
        .map_err(|e| {
            crate::i18n::fill(
                crate::i18n::OverlayKey::ErrorPinWindowCreate.text(),
                &[("e", &e.to_string())],
            )
        })?;

        // 禁用输入法：中文 IME 会截走 Y 等字母键（出候选字），贴图窗口内的
        // 边框快捷键将失效；贴图不输入文本，直接永久屏蔽（M2b 实测缺陷）。
        let _ = ImmAssociateContext(hwnd, HIMC(std::ptr::null_mut()));

        let mut win = PinWindow {
            home: (x, y, raw.width(), raw.height()),
            raw,
            scaled: pixmap,
            alpha: 255,
            pad,
            hwnd,
            mem_dc: HDC::default(),
            dib_bmp: HBITMAP::default(),
            dib_bits: std::ptr::null_mut(),
            dib_w: 0,
            dib_h: 0,
            dragging: false,
            drag_cursor: (0, 0),
            win_origin: (x, y),
        };
        border::capture(hwnd, border::capturable());
        win.rebind()?;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(Box::new(win)) as isize);
        // 分层窗口必须显式显示：UpdateLayeredWindow 不负责首次 ShowWindow，
        // 否则窗口创建成功但永不可见（M2b 实测缺陷）。顺带确保置顶。
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), x, y, 0, 0, SWP_NOSIZE | SWP_SHOWWINDOW);
        Ok(hwnd)
    }
}

impl PinWindow {
    pub(super) fn hwnd(&self) -> HWND {
        self.hwnd
    }

    /// 重建 DIB 并提交像素。缩放/透明度变化都走这里：重采样 → 合成 → 上屏。
    pub(super) fn rebind(&mut self) -> Result<(), String> {
        let need_dib =
            self.dib_bmp.0.is_null() || self.dib_w != self.scaled.width() || self.dib_h != self.scaled.height();
        unsafe {
            if need_dib {
                let (dc, bmp, bits) = create_dib(self.scaled.width(), self.scaled.height())?;
                if !self.mem_dc.0.is_null() {
                    let _ = DeleteDC(self.mem_dc);
                }
                if !self.dib_bmp.0.is_null() {
                    let _ = DeleteObject(self.dib_bmp.into());
                }
                self.mem_dc = dc;
                self.dib_bmp = bmp;
                self.dib_bits = bits;
                self.dib_w = self.scaled.width();
                self.dib_h = self.scaled.height();
            }
            // straight→已按 premultiplied 解析，这里仅合成透明度并转 BGRA
            let dest = std::slice::from_raw_parts_mut(self.dib_bits, self.scaled.data().len());
            scale::write_bgra(&self.scaled, self.alpha, dest);
        }
        self.present();
        Ok(())
    }

    /// 切换边框（M2b）：重新烘焙原图并重采样，保持内容左上角屏幕位置不动。
    pub(super) fn toggle_border(&mut self, on: bool) {
        let (cx, cy, w, h) = self.content_screen_rect();
        self.set_geometry(cx, cy, w, h, on);
    }
    pub(super) fn reset(&mut self) {
        let (x, y, w, h) = self.home;
        unsafe {
            let _ = KillTimer(Some(self.hwnd), super::zoom::TIMER_FINAL);
        }
        self.set_geometry(x + self.pad as i32, y + self.pad as i32, w, h, self.pad > 0);
    }
    fn set_geometry(&mut self, cx: i32, cy: i32, w: u32, h: u32, on: bool) {
        let pad = if on { border::pad() } else { 0 };
        let Some(content) = scale::resample(&self.raw, w, h) else {
            return;
        };
        let Some(framed) = border::with_border(&content, on) else {
            return;
        };
        self.scaled = framed;
        self.pad = pad;
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                Some(HWND_TOPMOST),
                cx - pad as i32,
                cy - pad as i32,
                self.scaled.width() as i32,
                self.scaled.height() as i32,
                SWP_NOACTIVATE,
            );
        }
        let _ = self.rebind();
    }
    pub(super) fn scale(&self) -> f32 {
        (self.scaled.width() - 2 * self.pad) as f32 / self.raw.width() as f32
    }
    pub(super) fn adjust_alpha(&mut self, delta: i32) {
        self.alpha = (self.alpha as i32 + delta).clamp(ALPHA_MIN as i32, 255) as u8;
        let _ = self.rebind();
    }

    /// 导出内容像素（右键复制/保存用）：去除边框扩展、premultiplied → straight。
    pub(super) fn export_content(&self) -> Option<Pixmap> {
        scale::extract_content(&self.scaled, self.pad, 1.)
    }

    /// UpdateLayeredWindow 提交当前 DIB 到窗口位置。
    fn present(&self) {
        unsafe {
            let rect = {
                let mut r = RECT::default();
                let _ = GetWindowRect(self.hwnd, &mut r);
                r
            };
            let ppt_dst = POINT {
                x: rect.left,
                y: rect.top,
            };
            let psize = SIZE {
                cx: rect.right - rect.left,
                cy: rect.bottom - rect.top,
            };
            let ppt_src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let _ = UpdateLayeredWindow(
                self.hwnd,
                Some(self.mem_dc),
                Some(&ppt_dst),
                Some(&psize),
                Some(self.mem_dc),
                Some(&ppt_src),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
        }
    }
}
