// SPDX-License-Identifier: GPL-3.0-only
//! 设置说明（I18N / ADR 0063）。绘制和点击命中共用位置，说明层不改变布局。
use super::{
    Panel,
    controls::{Item, Layout, PAD, RowId, Section},
    draw::draw_text,
};
use crate::i18n::SettingsKey as K;
use crate::overlay::{
    geometry::{SelRect, in_rect},
    shape::rounded_rect,
};
use crate::render::text::{FontSpec, measure};
use tiny_skia::Pixmap;

fn icons(panel: &Panel, layout: &Layout) -> Vec<(K, SelRect)> {
    let s = panel.scale;
    let d = (28. * s) as i32;
    let left = panel.nav_w() + (PAD as f32 * s) as i32;
    let mut icons = Vec::new();
    let mut add = |key, label: &str, size, y, left: i32| {
        let w = measure(label, &FontSpec::new(size * s)).0;
        icons.push((
            key,
            SelRect {
                x: left + w.ceil() as i32 + (4. * s) as i32,
                y,
                w: d,
                h: d,
            },
        ));
    };
    let header = match panel.section {
        Section::Hotkeys => Some(K::KeyModifierNote),
        Section::Toolbar => Some(K::ToolbarFooterHint),
        Section::Menu => Some(K::MenuHelp),
        Section::Drop => Some(K::DropMoveHint),
        _ => None,
    };
    if let Some(k) = header {
        add(k, panel.section.title(), 24., (18. * s) as i32, left);
    }
    for item in &layout.items {
        let Item::Row(r) = item else { continue };
        let k = match r.id {
            RowId::PinFrame => K::PinStyleHelp,
            RowId::WheelMode => K::WheelHelp,
            RowId::DropTimeout => K::DropTimeoutHelp,
            RowId::HotkeyRatio => K::KeyRatioHelp,
            RowId::HotkeyColorFormat => K::KeyFormatHelp,
            RowId::HotkeyColorCopy => K::KeyCopyHelp,
            RowId::HotkeyExit => K::KeyExitHelp,
            RowId::OpenLogFolder => K::LogHelp,
            RowId::QuickDir => K::DirHelp,
            RowId::DropEnabled => K::DropSaveHint,
            RowId::DropMinEdge => K::DropSizeHint,
            RowId::DropEnlarge => K::DropEnlargeHint,
            RowId::DropKeep => K::DropDismissHint,
            RowId::DropSpeed => K::DropSpeedHelp,
            RowId::DropRepulsion => K::DropRepulsionHelp,
            _ => continue,
        };
        add(k, r.label, 16., r.rect.y + (r.rect.h - d) / 2, r.rect.x + r.label_pad);
    }
    icons
}

pub(super) fn hit(panel: &Panel, x: i32, y: i32) -> Option<K> {
    icons(panel, &panel.layout())
        .into_iter()
        .find(|(_, r)| in_rect(*r, x, y))
        .map(|(k, _)| k)
}

const FONT: f32 = 15.;
fn lines(text: &str, width: f32, spec: &FontSpec) -> Vec<String> {
    let mut lines = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let mut end = rest.len();
        let mut prev = 0;
        for idx in rest.char_indices().skip(1).map(|(i, _)| i).chain([rest.len()]) {
            if measure(&rest[..idx], spec).0 > width {
                end = rest[..prev].rfind(' ').filter(|&i| i > 0).unwrap_or(prev);
                if end == 0 {
                    end = idx;
                }
                break;
            }
            prev = idx;
        }
        lines.push(rest[..end].trim().to_owned());
        rest = rest[end..].trim_start();
    }
    lines
}

pub(super) fn draw(pm: &mut Pixmap, panel: &Panel, layout: &Layout) {
    let s = panel.scale;
    let p = panel.palette;
    let icons = icons(panel, layout);
    for &(_, r) in &icons {
        crate::info::icon(pm, r, p.accent);
    }
    let Some(key) = panel.help else { return };
    let Some((_, r)) = icons.iter().find(|(k, _)| *k == key) else {
        return;
    };
    let pad = (12. * s) as i32;
    let line = (24. * s) as i32;
    let spec = FontSpec::new(FONT * s);
    let lines = lines(key.text(), 490. * s, &spec);
    let w = lines
        .iter()
        .map(|l| measure(l, &spec).0.ceil() as i32)
        .max()
        .unwrap_or_default()
        + 2 * pad;
    let h = lines.len() as i32 * line + 2 * pad;
    let x = (r.x - pad).min(panel.content_w() - w - pad);
    let y = if r.y + r.h + h + pad <= layout.height {
        r.y + r.h
    } else {
        r.y - h
    };
    rounded_rect(
        pm,
        SelRect { x, y, w, h },
        8. * s,
        [p.bg[0], p.bg[1], p.bg[2], 255],
        Some(p.border),
    );
    for (i, l) in lines.iter().enumerate() {
        draw_text(
            pm,
            (x + pad) as f32,
            (y + pad + line * i as i32) as f32,
            l,
            FONT * s,
            p.text,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn help_requires_an_explicit_click() {
        const {
            assert!(FONT >= 15.);
        }
        for section in [
            Section::General,
            Section::Hotkeys,
            Section::Drop,
            Section::Toolbar,
            Section::Save,
        ] {
            let mut p = Panel::for_test(section, crate::theme::Theme::Light);
            let icons = icons(&p, &p.layout());
            assert!(!icons.is_empty());
            for (key, r) in icons {
                assert!(p.help.is_none());
                p.on_click(r.x + r.w / 2, r.y + r.h / 2);
                assert_eq!(p.help, Some(key));
                p.on_click(0, 0);
                assert!(!p.config_dirty && p.help.is_none());
            }
        }
    }
}
