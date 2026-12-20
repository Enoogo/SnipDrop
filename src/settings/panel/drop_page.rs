// SPDX-License-Identifier: GPL-3.0-only
//! Drop 页（OUT-5 / ADR 0062）。总开关关闭时子设置仍可见，但不响应输入。

use super::Panel;
use super::controls::{self, Item, Layout, RowId, RowKind, Section};
use crate::overlay::shape::paint_of;
use crate::{
    i18n::SettingsKey as K,
    overlay::{geometry::SelRect, shape::rounded_rect},
};
use tiny_skia::{Pixmap, Rect, Transform};

pub(super) fn commit(panel: &mut Panel, id: RowId, text: &str) {
    let d = &mut panel.config.drop;
    let old = *d;
    if id == RowId::DropTimeout {
        if let Ok(ms) = text.trim().parse() {
            d.timeout_ms = ms
        }
    } else if id == RowId::DropScale {
        if let Some(v) = crate::settings::DropConfig::parse(text) {
            d.percent = v;
        }
    } else if let Ok(v) = text.trim().parse::<u16>() {
        match id {
            RowId::DropMinEdge => d.min_edge = v,
            RowId::DropEnlargeEdge if v > 0 => d.enlarge_edge = v,
            RowId::DropRadius => d.radius = v,
            RowId::DropRepulsion => d.repulsion = v,
            RowId::DropSlowTime if v > 0 => d.slow_ms = v,
            RowId::DropSpeed => d.speed_px_s = v,
            _ => {}
        }
    }
    panel.config_dirty |= old != *d;
}

pub(super) fn disabled(panel: &Panel, id: RowId) -> bool {
    let c = &panel.config;
    let d = c.drop;
    match id {
        RowId::ControlSnap => !c.window_snap,
        RowId::PinColor | RowId::PinWidth => !c.pin_border,
        RowId::DropEnabled | RowId::PinCapture => false,
        RowId::DropWheel | RowId::HotkeyCopyDrop | RowId::HotkeyClearDrop => !d.enabled,
        RowId::HotkeyColorFormat | RowId::HotkeyColorCopy => !c.color_picker,
        RowId::SaveNotify | RowId::QuickOnExist => d.enabled,
        RowId::DropEnlargeEdge => !d.enabled || !d.enlarge,
        RowId::DropRadius => !d.enabled || !d.rounded,
        RowId::DropRepulsion => !d.enabled || d.allow_overlap,
        _ => panel.section == Section::Drop && !d.enabled,
    }
}

pub(super) fn draw(pm: &mut Pixmap, panel: &Panel, layout: &Layout) {
    let p = panel.palette;
    for item in &layout.items {
        let Item::Row(row) = item else { continue };
        let r = row.rect;
        if disabled(panel, row.id)
            && let Some(mask) = Rect::from_xywh(r.x as f32, r.y as f32, r.w as f32, r.h as f32)
        {
            pm.fill_rect(
                mask,
                &paint_of([p.bg[0], p.bg[1], p.bg[2], 145]),
                Transform::identity(),
                None,
            );
        }
    }
}

const CAPTURE: [(RowId, RowKind, K); 10] = [
    (RowId::DropEdit, RowKind::Toggle, K::DropEdit),
    (RowId::DropScale, RowKind::TextInput, K::DropScale),
    (RowId::DropMinEdge, RowKind::TextInput, K::DropMinEdge),
    (RowId::DropEnlarge, RowKind::Toggle, K::DropEnlarge),
    (RowId::DropEnlargeEdge, RowKind::TextInput, K::DropEnlargeEdge),
    (RowId::DropShadow, RowKind::Toggle, K::DropShadow),
    (RowId::DropAnimate, RowKind::Toggle, K::DropAnimate),
    (RowId::DropSlide, RowKind::Toggle, K::DropSlide),
    (RowId::DropRounded, RowKind::Toggle, K::DropRounded),
    (RowId::DropRadius, RowKind::TextInput, K::DropRadius),
];
const INTERACTION: [(RowId, RowKind, K); 10] = [
    (RowId::DropCorner, RowKind::Select, K::DropCorner),
    (RowId::DropOrder, RowKind::Select, K::DropOrder),
    (RowId::DropOverlap, RowKind::Toggle, K::DropOverlap),
    (RowId::DropRepulsion, RowKind::TextInput, K::DropRepulsion),
    (RowId::DropSpeed, RowKind::TextInput, K::DropSpeed),
    (RowId::DropSlowTime, RowKind::TextInput, K::DropSlowTime),
    (RowId::DropTimeout, RowKind::TextInput, K::DropTimeout),
    (RowId::DropKeep, RowKind::Toggle, K::DropKeep),
    (RowId::DropCapture, RowKind::Toggle, K::DropCapture),
    (RowId::PinCapture, RowKind::Toggle, K::PinCapture),
];

pub(super) fn rows(y0: i32, s: f32, items: &mut Vec<Item>) {
    let px = |v: f32| (v * s).round() as i32;
    let left = px((controls::NAV_W + controls::PAD) as f32);
    let width = px(controls::W as f32) - left - px(controls::PAD as f32);
    let gap = px(36.);
    let cell = (width - gap) / 2;
    let master = controls::mk_row_tall(
        RowId::DropEnabled,
        RowKind::Toggle,
        K::DropEnabled.text(),
        y0,
        s,
        px(44.),
    );
    items.push(Item::Row(master));
    for (column, specs) in [CAPTURE, INTERACTION].into_iter().enumerate() {
        let x = left + column as i32 * (cell + gap);
        for (i, (id, kind, label)) in specs.into_iter().enumerate() {
            let top = 44. + 40. * i as f32 + if i < [5, 7][column] { 30. } else { 60. };
            let y = y0 + px(top);
            let h = px(top + 40.) - px(top);
            let mut row = controls::mk_row_tall(id, kind, label.text(), y, s, h);
            row.rect = SelRect { x, y, w: cell, h };
            row.label_pad = if matches!(id, RowId::DropEnlargeEdge | RowId::DropRadius | RowId::DropRepulsion) {
                px(16.)
            } else {
                0
            };
            row.hover = SelRect {
                x: x - px(6.),
                y,
                w: cell + px(12.),
                h,
            };
            let w = px(match kind {
                RowKind::TextInput => 105.,
                RowKind::Select => 161.,
                _ => controls::TOGGLE_W as f32,
            });
            let ch = if kind == RowKind::TextInput {
                px(controls::INPUT_H as f32)
            } else {
                h
            };
            row.control = SelRect {
                x: x + cell - w,
                y: y + (h - ch) / 2,
                w,
                h: ch,
            };
            items.push(Item::Row(row));
        }
    }
}

pub(super) fn background(pm: &mut Pixmap, panel: &Panel, layout: &Layout) {
    if panel.section != Section::Drop {
        return;
    }
    let (s, p) = (panel.scale, panel.palette);
    for it in &layout.items {
        let Item::Row(row) = it else { continue };
        let title = match row.id {
            RowId::DropEnabled => {
                rounded_rect(pm, row.hover, 14. * s, p.container, None);
                continue;
            }
            RowId::DropEdit => K::DropCaptureTitle,
            RowId::DropShadow => K::DropLookTitle,
            RowId::DropCorner => K::DropPlaceTitle,
            RowId::DropKeep => K::DropActionTitle,
            _ => continue,
        };
        super::draw::draw_text(
            pm,
            row.rect.x as f32,
            row.rect.y as f32 - 23. * s,
            title.text(),
            15. * s,
            p.accent,
        );
    }
}
