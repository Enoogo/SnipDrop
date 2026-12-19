// SPDX-License-Identifier: GPL-3.0-only
//! Drop 页（OUT-5 / ADR 0062）。总开关关闭时两项子设置仍可见，但不响应输入。

use super::Panel;
use super::controls::{Item, Layout, RowId, Section};
use crate::i18n::SettingsKey as K;
use crate::overlay::shape::paint_of;
use tiny_skia::{Pixmap, Rect, Transform};

const BODY_SIZE: f32 = 15.0;

pub(super) fn disabled(panel: &Panel, id: RowId) -> bool {
    !panel.config.drop.enabled && matches!(id, RowId::DropEdit | RowId::DropScale)
}

pub(super) fn draw(pm: &mut Pixmap, panel: &Panel, layout: &Layout) {
    if panel.section != Section::Drop {
        return;
    }
    let p = panel.palette;
    let s = panel.scale;
    let mut top = 0.0f32;
    let mut x = 0.0;
    let mut width = 0.0;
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
        x = (r.x + row.label_pad) as f32;
        width = (r.w - row.label_pad) as f32;
        top = top.max((r.y + r.h) as f32);
    }
    let line = |pm: &mut Pixmap, offset: f32, key: K| {
        super::draw::draw_text(pm, x, top + offset * s, key.text(), BODY_SIZE * s, p.text_dim);
    };
    line(pm, 6., K::DropScaleHint);
    if let Some(rule) = Rect::from_xywh(x, top + 52. * s, width, s) {
        pm.fill_rect(rule, &paint_of(p.divider), Transform::identity(), None);
    }
    line(pm, 76., K::DropSaveHint);
    line(pm, 106., K::DropMoveHint);
    line(pm, 136., K::DropDismissHint);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drop_instructions_fit_all_languages() {
        use crate::render::text::{FontSpec, measure};
        const {
            assert!(BODY_SIZE >= 15.);
        }
        for lang in crate::i18n::Lang::ALL {
            for key in [K::DropScaleHint, K::DropSaveHint, K::DropMoveHint, K::DropDismissHint] {
                let t = crate::i18n::text(lang, crate::i18n::Key::Settings(key));
                assert!(measure(t, &FontSpec::new(BODY_SIZE)).0 <= 548.0, "{t}");
            }
        }
    }
}
