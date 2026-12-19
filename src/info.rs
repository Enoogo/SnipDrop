// SPDX-License-Identifier: GPL-3.0-only
//! 统一的说明入口（I18N）。矢量绘制以避开字体缺字和 emoji 替换。
use crate::overlay::geometry::SelRect;
use crate::overlay::shape::{rounded_rect, rounded_rect_outline};
use tiny_skia::Pixmap;

pub(crate) fn icon(pm: &mut Pixmap, hit: SelRect, color: [u8; 4]) {
    let d = hit.w.min(hit.h);
    let unit = d as f32 / 28.;
    let part = |x: f32, y: f32, w: f32, h: f32| SelRect {
        x: hit.x + (hit.w - d) / 2 + (x * unit).round() as i32,
        y: hit.y + (hit.h - d) / 2 + (y * unit).round() as i32,
        w: ((w * unit).round() as i32).max(1),
        h: ((h * unit).round() as i32).max(1),
    };
    rounded_rect_outline(pm, part(5., 5., 18., 18.), 9. * unit, color);
    for r in [part(13., 9., 2., 2.), part(13., 13., 2., 6.)] {
        rounded_rect(pm, r, unit, color, None);
    }
}
