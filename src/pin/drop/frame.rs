// SPDX-License-Identifier: GPL-3.0-only
//! 预览外观（OUT-5）。分层窗口使用预乘 BGRA。只在尺寸或样式改变时重绘。
use crate::settings::DropConfig;
use tiny_skia::Pixmap;
use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION, DeleteDC, DeleteObject};
use windows::Win32::UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Frame {
    w: i32,
    h: i32,
    pad: i32,
    radius: i32,
}

impl Frame {
    pub(super) fn new(r: RECT, cfg: DropConfig) -> Self {
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        Self {
            w,
            h,
            pad: if cfg.shadow { 10 } else { 0 },
            radius: if cfg.rounded {
                (cfg.radius as i32).min(w.min(h) / 2)
            } else {
                0
            },
        }
    }

    pub(super) fn origin(self, r: RECT) -> POINT {
        POINT {
            x: r.left - self.pad,
            y: r.top - self.pad,
        }
    }

    fn render(self, image: &Pixmap) -> Option<Vec<u8>> {
        let Self { w, h, pad, radius } = self;
        let scaled;
        let src = if image.width() as i32 == w && image.height() as i32 == h {
            image
        } else {
            scaled = super::super::scale::resample(image, w as u32, h as u32)?;
            &scaled
        };
        let mut pixels = vec![0; (w + pad * 2) as usize * (h + pad * 2) as usize * 4];
        let stride = (w + 2 * pad) as usize * 4;
        for (j, line) in pixels.chunks_exact_mut(stride).enumerate() {
            let y = j as i32 - pad;
            for (i, p) in line.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let x = i as i32 - pad;
                let dx = (radius - x.min(w - 1 - x)) as f32 - 0.5;
                let dy = (radius - y.min(h - 1 - y)) as f32 - 0.5;
                if dx <= 0. && dy <= 0. {
                    let idx = ((y * w + x) * 4) as usize;
                    p.copy_from_slice(&src.data()[idx..idx + 4]);
                    p.swap(0, 2);
                    continue;
                }
                let dist = (dx.max(0.).powi(2) + dy.max(0.).powi(2)).sqrt() - radius as f32;
                let cover = (0.5 - dist).clamp(0., 1.);
                if cover > 0. && (0..w).contains(&x) && (0..h).contains(&y) {
                    let idx = ((y * w + x) * 4) as usize;
                    for (dest, k) in p.iter_mut().zip([2, 1, 0, 3]) {
                        *dest = (src.data()[idx + k] as f32 * cover).round() as u8;
                    }
                }
                if pad > 0 && p[3] < 255 {
                    let shadow = 86. * (1. - dist.max(0.) / pad as f32).max(0.).powi(2);
                    p[3] += (shadow * (1. - p[3] as f32 / 255.)).round() as u8;
                }
            }
        }
        Some(pixels)
    }

    pub(super) fn present(self, hwnd: HWND, image: &Pixmap, pos: POINT) -> bool {
        let Some(pixels) = self.render(image) else { return false };
        let size = SIZE {
            cx: self.w + 2 * self.pad,
            cy: self.h + 2 * self.pad,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
            BlendFlags: 0,
        };
        unsafe {
            let Ok((dc, bmp, bits)) = super::super::dib::create_dib(size.cx as u32, size.cy as u32) else {
                return false;
            };
            std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits, pixels.len());
            let shown = UpdateLayeredWindow(
                hwnd,
                None,
                Some(&pos),
                Some(&size),
                Some(dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
            .is_ok();
            let _ = DeleteDC(dc);
            let _ = DeleteObject(bmp.into());
            shown
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alpha_mask_and_shadow_leave_image_untouched() {
        let mut image = Pixmap::new(24, 18).unwrap();
        image.fill(tiny_skia::Color::from_rgba8(255, 32, 16, 255));
        let r = RECT {
            left: 0,
            top: 0,
            right: 24,
            bottom: 18,
        };
        let mut cfg = DropConfig {
            shadow: false,
            rounded: false,
            ..Default::default()
        };
        assert_eq!(&Frame::new(r, cfg).render(&image).unwrap()[..4], &[16, 32, 255, 255]);
        cfg.rounded = true;
        cfg.radius = 999;
        let f = Frame::new(r, cfg);
        assert_eq!(f.radius, 9);
        assert_eq!(f.render(&image).unwrap()[3], 0);
        cfg.shadow = true;
        let pixels = Frame::new(r, cfg).render(&image).unwrap();
        assert_eq!(pixels[3], 0);
        assert!((1..255).contains(&pixels[(9 * 44 + 22) * 4 + 3]));
        assert_eq!(&image.data()[..4], &[255, 32, 16, 255]);
    }
}
