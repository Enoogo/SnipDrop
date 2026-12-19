// SPDX-License-Identifier: GPL-3.0-only
//! 统一的说明入口（I18N）。
use crate::overlay::geometry::SelRect;
use crate::render::icon::{Icon, draw};
use tiny_skia::Pixmap;

pub(crate) fn icon(pm: &mut Pixmap, hit: SelRect, color: [u8; 4]) {
    draw(
        pm,
        Icon::Info,
        (hit.x + hit.w / 2) as f32,
        (hit.y + hit.h / 2) as f32,
        hit.w.min(hit.h) as f32 * 0.92,
        color,
    );
}
