// SPDX-License-Identifier: GPL-3.0-only
//! 「工具栏」页专用绘制（EDT-16，issue #143）：组头三态勾选框。
//! 从 `draw` 拆出，保证单文件不超过 300 行。

use crate::render::{
    icon::{self, Icon},
    text as dwrite,
};
use crate::settings::GroupState;
use tiny_skia::Pixmap;

use super::Panel;
use super::controls::RowId;
use super::draw::draw_text;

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
        p.text_dim,
    );

    let width = dwrite::measure(row.label, &dwrite::FontSpec::new(size)).0;
    let glyph = match state {
        GroupState::None => Icon::Empty,
        GroupState::All => Icon::Checked,
        GroupState::Partial => Icon::Partial,
    };
    let x = (row.rect.x + row.label_pad) as f32 + width + 18. * s;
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
