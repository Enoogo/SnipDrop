// SPDX-License-Identifier: GPL-3.0-only
//! 「工具栏」页专用绘制（EDT-16，issue #143）：组头三态勾选框。
//! 从 `draw` 拆出，保证单文件不超过 300 行。

use crate::render::icon::{self, Icon};
use crate::settings::GroupState;
use tiny_skia::Pixmap;

use super::Panel;
use super::controls::{Item, Layout, Row, RowId, Section, toolbar_layout as list};
use super::draw::draw_text;
use super::reorder;
use crate::overlay::shape::rounded_rect;

/// 组头（EDT-16）：组名（小一号的次要色）+ 右侧三态勾选框。
/// 勾选框表达「全显 / 部分可见 / 全隐」，整行可点（点一下就批量切换）。
pub(super) fn draw_group(pixmap: &mut Pixmap, panel: &Panel, row: &super::controls::Row, hovered: bool) {
    let p = panel.palette;
    let s = panel.scale;
    let RowId::ToolbarGroup(group) = row.id else {
        return;
    };
    let state = panel.config.toolbar.group_state(group);
    // 组名是分节标签，不是可调项：小一号字 + 次要色
    let size = 15.0 * s;

    let ly = row.rect.y as f32 + (row.rect.h as f32 - size * 1.2) / 2.0;
    draw_text(
        pixmap,
        row.rect.x as f32 + row.label_pad as f32,
        ly,
        row.label,
        size,
        p.accent,
    );

    let glyph = match state {
        GroupState::None => Icon::Empty,
        GroupState::All => Icon::Checked,
        GroupState::Partial => Icon::Partial,
    };
    let x = (row.control.x + row.control.w / 2) as f32;
    icon::draw(
        pixmap,
        glyph,
        x,
        (row.rect.y + row.rect.h / 2) as f32,
        23. * s,
        if state == GroupState::None && !hovered {
            p.text_dim
        } else {
            p.accent
        },
    );
}

pub(super) fn leading(pm: &mut Pixmap, panel: &Panel, row: &super::controls::Row, slot: crate::settings::ToolbarSlot) {
    use crate::{
        overlay::{geometry::SelRect, toolbar},
        settings::ToolbarSlot as S,
    };
    let s = panel.scale;
    let p = panel.palette;
    let cx = row.rect.x as f32 + 56. * s;
    let cy = (row.rect.y + row.rect.h / 2) as f32;
    let glyph = match slot {
        S::Move => Icon::Move,
        S::Tool(crate::editor::Tool::Number) => toolbar::badge_icon(panel.config.badge_mark),
        S::Tool(tool) => toolbar::tool_icon(tool),
        S::Fill => Icon::Fill,
        S::Line => Icon::Line,
        S::Undo => Icon::Undo,
        S::Redo => Icon::Redo,
        S::TextRow => Icon::Bold,
        S::Pin => Icon::Pin,
        S::Longshot => Icon::Longshot,
        S::Copy => Icon::Copy,
        S::Save => Icon::Save,
        S::QuickSave => Icon::QuickSave,
        S::Color(i) => {
            let d = (28. * s) as i32;
            let colors = panel.config.swatch_colors;
            let gradient = crate::editor::Gradient::seed(colors[0]);
            toolbar::swatch(
                pm,
                SelRect {
                    x: cx as i32 - d / 2,
                    y: cy as i32 - d / 2,
                    w: d,
                    h: d,
                },
                colors[i.min(colors.len() - 1)],
                (i == crate::editor::GRADIENT_SWATCH).then_some(&gradient),
                false,
                p,
            );
            return;
        }
    };
    icon::draw(
        pm,
        glyph,
        cx,
        cy,
        25. * s,
        if panel.config.toolbar.visible(slot) {
            p.accent
        } else {
            p.text_dim
        },
    );
}

pub(super) fn handle(pm: &mut Pixmap, panel: &Panel, row: &Row) {
    let (s, p) = (panel.scale, panel.palette);
    let active = panel.reorder.source() == Some(row.id);
    if active || row.kind == super::controls::RowKind::Group {
        rounded_rect(
            pm,
            row.rect,
            12. * s,
            if active { p.accent_soft } else { p.container },
            None,
        );
    }
    // Material Symbols 的 drag_indicator 已由 Drop 导航项引入。
    icon::draw(
        pm,
        Icon::Drop,
        row.rect.x as f32 + list::HANDLE * s / 2.,
        (row.rect.y + row.rect.h / 2) as f32,
        24. * s,
        if active { p.accent } else { p.text_dim },
    );
}

pub(super) fn draw_list(pm: &mut Pixmap, panel: &Panel, layout: &Layout) {
    if panel.section != Section::Toolbar {
        return;
    }
    let (s, p) = (panel.scale, panel.palette);
    let (track, thumb) = reorder::scrollbar(panel);
    rounded_rect(pm, track, 3. * s, p.container, None);
    rounded_rect(pm, thumb, 3. * s, p.border, None);
    let hint = crate::i18n::SettingsKey::ToolbarDragHint.text();
    let w = crate::render::text::measure(hint, &crate::render::text::FontSpec::new(15. * s)).0;
    draw_text(
        pm,
        panel.content_w() as f32 - 38. * s - w,
        26. * s,
        hint,
        15. * s,
        p.text_dim,
    );
    if let Some((target, after)) = panel.reorder.marker(&panel.config.toolbar) {
        for it in &layout.items {
            if let Item::Row(row) = it
                && row.id == target
            {
                let mut line = row.rect;
                if after {
                    line.y += line.h;
                }
                line.h = (3. * s).round() as i32;
                line.y -= line.h / 2;
                rounded_rect(pm, line, s, p.accent, None);
            }
        }
    }
}
