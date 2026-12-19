// SPDX-License-Identifier: GPL-3.0-only
//! Drop 页（OUT-5 / ADR 0062）。总开关关闭时子设置仍可见，但不响应输入。

use super::Panel;
use super::controls::{Item, Layout, RowId, Section};
use crate::overlay::shape::paint_of;
use tiny_skia::{Pixmap, Rect, Transform};

pub(super) fn commit(panel: &mut Panel, id: RowId, text: &str) {
    let d = &mut panel.config.drop;
    let old = *d;
    if id == RowId::DropScale {
        if let Some(v) = crate::settings::DropConfig::parse(text) {
            d.percent = v;
        }
    } else if let Ok(v) = text.trim().parse::<u16>() {
        match id {
            RowId::DropMinEdge => d.min_edge = v,
            RowId::DropEnlargeEdge if v > 0 => d.enlarge_edge = v,
            RowId::DropRadius => d.radius = v,
            RowId::DropRepulsion => d.repulsion = v,
            RowId::DropDwellTime if v > 0 => d.dwell_ms = v,
            RowId::DropDwellRadius if v > 0 => d.dwell_radius = v,
            _ => {}
        }
    }
    panel.config_dirty |= old != *d;
}

pub(super) fn disabled(panel: &Panel, id: RowId) -> bool {
    panel.section == Section::Drop
        && id != RowId::DropEnabled
        && (!panel.config.drop.enabled
            || (matches!(id, RowId::DropArrange | RowId::DropMenuEdit) && !panel.config.drop.click_menu)
            || (id == RowId::DropEnlargeEdge && !panel.config.drop.enlarge)
            || (id == RowId::DropRadius && !panel.config.drop.rounded)
            || (id == RowId::DropRepulsion && panel.config.drop.allow_overlap))
}

pub(super) fn draw(pm: &mut Pixmap, panel: &Panel, layout: &Layout) {
    if panel.section != Section::Drop {
        return;
    }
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
