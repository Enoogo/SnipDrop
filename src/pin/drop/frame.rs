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
    // 小图贴住工作区右边或底边时，悬停画布向反方向展开。
    shift: (i32, i32),
    pub(super) hover: bool,
}

impl Frame {
    pub(super) fn new(r: RECT, cfg: DropConfig) -> Self {
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let shift = if w < 28 || h < 28 {
            let work = crate::app::work_area_at(r.left, r.top);
            (
                (r.left + 28 - work.right).clamp(0, (28 - w).max(0)),
                (r.top + 28 - work.bottom).clamp(0, (28 - h).max(0)),
            )
        } else {
            (0, 0)
        };
        Self {
            w,
            h,
            shift,
            hover: false,
            pad: if cfg.shadow { 10 } else { 0 },
            radius: if cfg.rounded {
                (cfg.radius as i32).min(w.min(h) / 2)
            } else {
                0
            },
        }
    }

    pub(super) fn origin(self, r: RECT) -> POINT {
        let (dx, dy) = if self.hover { self.shift } else { (0, 0) };
        POINT {
            x: r.left - self.pad - dx,
            y: r.top - self.pad - dy,
        }
    }

    fn render(self, image: &Pixmap) -> Option<Vec<u8>> {
        let Self { w, h, pad, radius, .. } = self;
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

    /// 小图和按钮之间的空隙允许鼠标通过，只有圆内可以关闭。
    pub(super) fn hover_area(self, x: i32, y: i32) -> bool {
        self.hover && (self.pad..self.pad + 28).contains(&x) && (self.pad..self.pad + 28).contains(&y)
    }

    pub(super) fn hit(self, x: i32, y: i32) -> bool {
        let center = self.pad + 16;
        self.hover && i64::from(x - center).pow(2) + i64::from(y - center).pow(2) <= 12 * 12
    }

    pub(super) fn surface(self, image: &Pixmap) -> Option<Pixmap> {
        let size = tiny_skia::IntSize::from_wh((self.w + 2 * self.pad) as u32, (self.h + 2 * self.pad) as u32)?;
        let mut pm = Pixmap::from_vec(self.render(image)?, size)?;
        if self.hover {
            let min = (2 * self.pad + 28) as u32;
            if self.w < 28 || self.h < 28 {
                let mut wide = Pixmap::new(pm.width().max(min), pm.height().max(min))?;
                // Windows 会让 alpha 为 0 的像素穿透，手动留一条可通过的悬停区域。
                wide.fill_rect(
                    tiny_skia::Rect::from_xywh(self.pad as f32, self.pad as f32, 28., 28.)?,
                    &crate::overlay::shape::paint_of([0, 0, 0, 1]),
                    tiny_skia::Transform::identity(),
                    None,
                );
                wide.draw_pixmap(
                    self.shift.0,
                    self.shift.1,
                    pm.as_ref(),
                    &Default::default(),
                    tiny_skia::Transform::identity(),
                    None,
                );
                pm = wide;
            }
            let c = (self.pad + 16) as f32;
            let circle = tiny_skia::PathBuilder::from_circle(c, c, 12.)?;
            // 这里的缓冲区已经是 BGRA，使用灰阶颜色。
            pm.fill_path(
                &circle,
                &crate::overlay::shape::paint_of([24, 24, 24, 176]),
                tiny_skia::FillRule::Winding,
                tiny_skia::Transform::identity(),
                None,
            );
            crate::render::icon::draw(&mut pm, crate::render::icon::Icon::Cross, c, c, 15., [255; 4]);
        }
        Some(pm)
    }

    pub(super) fn present(self, hwnd: HWND, image: &Pixmap, pos: POINT) -> bool {
        self.surface(image).is_some_and(|pm| Self::upload(hwnd, &pm, pos, 255))
    }

    pub(super) fn upload(hwnd: HWND, pm: &Pixmap, pos: POINT, alpha: u8) -> bool {
        let pixels = pm.data();
        let size = SIZE {
            cx: pm.width() as i32,
            cy: pm.height() as i32,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: alpha,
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
    fn tiny_preview_at_screen_edge_keeps_a_path_to_close() {
        let work = crate::app::work_area_at(0, 0);
        let r = RECT {
            left: work.right - 2,
            top: work.bottom - 3,
            right: work.right,
            bottom: work.bottom,
        };
        let mut f = Frame::new(
            r,
            DropConfig {
                shadow: false,
                ..Default::default()
            },
        );
        let img = Pixmap::new(2, 3).unwrap();
        assert_eq!(f.origin(r).x, r.left);
        assert!(!f.hit(16, 16));
        f.hover = true;
        let pm = f.surface(&img).unwrap();
        assert_eq!((pm.width(), pm.height()), (28, 28));
        assert_eq!((f.origin(r).x, f.origin(r).y), (work.right - 28, work.bottom - 28));
        assert!(f.hit(16, 16) && !f.hit(27, 27));
        for i in 16..28 {
            assert!(f.hover_area(i, i) && pm.pixel(i as u32, i as u32).unwrap().alpha() > 0);
        }
    }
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

#[test]
#[ignore = "renders a thumbnail example from the manual"]
fn manual_thumbnail_preview() {
    let source = Pixmap::load_png("Pictures/drop.png").unwrap();
    let sample = source
        .clone_rect(tiny_skia::IntRect::from_xywh(189, 10, 689, 276).unwrap())
        .unwrap();
    let mut f = Frame::new(
        RECT {
            left: 0,
            top: 0,
            right: 452,
            bottom: 181,
        },
        DropConfig::default(),
    );
    f.hover = true;
    let mut pm = f.surface(&sample).unwrap();
    for px in pm.data_mut().as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    pm.save_png("target/thumbnail.png").unwrap();
}
