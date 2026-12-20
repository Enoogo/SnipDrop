// SPDX-License-Identifier: GPL-3.0-only
//! EDT-16 工具栏配置页。滚动单位为完整一行，绘制和点击共用可见行。
use super::{CONTENT_HEADER_H, H, Item, Layout, NAV_W, PAD, RowId, RowKind, Section, W, mk_toggle_cell};
use crate::settings::{ToolbarConfig, ToolbarGroup, ToolbarSlot};

pub(in crate::settings::panel) const VISIBLE: usize = 11;
pub(in crate::settings::panel) const HANDLE: f32 = 36.;
pub(in crate::settings::panel) fn max_scroll() -> usize {
    (ToolbarSlot::all().count() + ToolbarGroup::ALL.len()).saturating_sub(VISIBLE)
}
pub(in crate::settings::panel) fn top(s: f32) -> i32 {
    (CONTENT_HEADER_H as f32 * s) as i32
}
pub(in crate::settings::panel) fn row_h(s: f32) -> i32 {
    (45. * s).round() as i32
}

pub(in crate::settings::panel) fn order(cfg: &ToolbarConfig) -> Vec<RowId> {
    let mut out = Vec::new();
    for group in cfg.groups() {
        out.push(RowId::ToolbarGroup(group));
        out.extend(cfg.slots(group).into_iter().map(RowId::Toolbar));
    }
    out
}

pub(super) fn toolbar_rows(s: f32, cfg: &ToolbarConfig, offset: usize, items: &mut Vec<Item>) {
    let x = ((NAV_W + PAD) as f32 * s) as i32;
    let w = ((W - PAD - 8) as f32 * s) as i32 - x;
    let h = row_h(s);
    for (i, id) in order(cfg).into_iter().skip(offset).take(VISIBLE).enumerate() {
        let (label, inset) = match id {
            RowId::ToolbarGroup(g) => (g.title(), 42.),
            RowId::Toolbar(slot) => (slot.label(), 80.),
            _ => unreachable!(),
        };
        let mut row = mk_toggle_cell(id, label, x, top(s) + i as i32 * h, w, h, s);
        if matches!(id, RowId::ToolbarGroup(_)) {
            row.kind = RowKind::Group;
        }
        row.label_pad = (inset * s) as i32;
        row.hover = row.rect;
        items.push(Item::Row(row));
    }
}

pub(in crate::settings::panel) fn layout(s: f32, cfg: &ToolbarConfig, offset: usize) -> Layout {
    let mut items = Section::ALL.into_iter().map(Item::Nav).collect();
    toolbar_rows(s, cfg, offset, &mut items);
    Layout {
        items,
        height: (H as f32 * s) as i32,
        tab_bar: None,
    }
}

pub(in crate::settings::panel) fn menu_rows(s: f32, cfg: &crate::settings::MenuConfig, items: &mut Vec<Item>) {
    let x = ((NAV_W + PAD) as f32 * s) as i32;
    let w = ((W - PAD - 8) as f32 * s) as i32 - x;
    let h = row_h(s);
    let mut y = top(s);
    for action in cfg.items() {
        let mut row = mk_toggle_cell(RowId::Menu(action), action.label(), x, y, w, h, s);
        row.label_pad = (80. * s) as i32;
        row.hover = row.rect;
        items.push(Item::Row(row));
        y += h;
    }
    items.push(Item::Row(mk_toggle_cell(
        RowId::DropWheel,
        crate::i18n::SettingsKey::DropWheel.text(),
        x,
        y + h / 2,
        w,
        h,
        s,
    )));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_list_is_reachable_at_every_dpi() {
        let cfg = ToolbarConfig::default();
        let ids = order(&cfg);
        for s in [1., 1.25, 1.5, 1.75, 2.] {
            for offset in 0..=max_scroll() {
                let l = layout(s, &cfg, offset);
                let mut rows = 0;
                for item in &l.items {
                    let Item::Row(r) = item else { continue };
                    assert_eq!(r.id, ids[offset + rows]);
                    assert_eq!(r.rect.y, top(s) + row_h(s) * rows as i32);
                    assert!(r.rect.y + r.rect.h < l.height);
                    rows += 1;
                }
                assert_eq!(rows, VISIBLE);
            }
        }
    }
}
