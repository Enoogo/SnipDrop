// SPDX-License-Identifier: GPL-3.0-only
//! 设置面板自绘（M3）：tiny-skia 绘制控件，文字经 DirectWrite 栅格化（PRD §6.4）。
//! 布局：左侧分类导航 + 右侧内容区。

use crate::render::icon::{self, Icon};
use tiny_skia::{Pixmap, Transform};

use crate::editor::Point;
use crate::i18n::SettingsKey as K;
use crate::overlay::geometry::SelRect;
use crate::overlay::shape::rounded_rect;
use crate::render::text as dwrite;

use super::Panel;
use super::controls::{Item, Layout, RowId, RowKind, Section};

/// 绘制整个面板：背景 → 页签容器 → 导航栏 → 节标题 → 内容行。
pub(super) fn render(pixmap: &mut Pixmap, panel: &Panel, layout: &Layout) {
    let p = panel.palette;
    let s = panel.scale;
    let nav = panel.nav_w();
    let margin = (8. * s) as i32;
    pixmap.fill(tiny_skia::Color::from_rgba8(
        p.container[0],
        p.container[1],
        p.container[2],
        255,
    ));
    let body = SelRect {
        x: nav,
        y: margin,
        w: panel.content_w() - nav - margin,
        h: layout.height - 2 * margin,
    };
    rounded_rect(pixmap, body, 24. * s, p.bg, None);
    if let Some(bar) = layout.tab_bar {
        rounded_rect(pixmap, bar, 22. * s, p.container, None);
    }
    super::drop_page::background(pixmap, panel, layout);
    super::about::draw(pixmap, panel);
    let mut nav_idx = 0usize;
    let mut row_idx = 0usize;
    for item in &layout.items {
        match item {
            Item::Nav(sec) => {
                draw_nav_item(pixmap, panel, *sec, nav_idx);
                nav_idx += 1;
            }
            Item::Tab(tab) => draw_tab(pixmap, panel, tab),
            Item::Row(row) => {
                draw_row(pixmap, panel, row, row_idx);
                row_idx += 1;
            }
        }
    }
    draw_content_header(pixmap, panel);
    super::toolbar_page::draw_list(pixmap, panel, layout);
    super::appearance::draw(pixmap, panel);
    super::drop_page::draw(pixmap, panel, layout);
    super::info::draw(pixmap, panel, layout);
    super::savepage::draw_help(pixmap, panel);
    super::savepage::draw_list(pixmap, panel, layout);
}

fn draw_nav_item(pixmap: &mut Pixmap, panel: &Panel, sec: Section, idx: usize) {
    let p = panel.palette;
    let s = panel.scale;
    let h = (super::controls::NAV_H as f32 * s) as i32;
    let cy = (8. * s) as i32 + idx as i32 * h + h / 2;
    let x = (12. * s) as i32;
    let rect = SelRect {
        x,
        y: cy - (26. * s) as i32,
        w: panel.nav_w() - 2 * x,
        h: (52. * s) as i32,
    };
    let selected = panel.section == sec;
    if selected || panel.nav_hover == Some(sec) {
        rounded_rect(
            pixmap,
            rect,
            26. * s,
            if selected { p.accent_soft } else { p.row_hover },
            None,
        );
    }
    let color = if selected { p.accent } else { p.text_dim };
    let glyph = match sec {
        Section::General => Icon::General,
        Section::Toolbar => Icon::Toolbar,
        Section::Menu => Icon::Menu,
        Section::Hotkeys => Icon::Keys,
        Section::Appearance => Icon::Theme,
        Section::Save => Icon::Storage,
        Section::Drop => Icon::Drop,
        Section::About => Icon::Info,
    };
    icon::draw(pixmap, glyph, 36. * s, cy as f32, 26. * s, color);
    draw_text(pixmap, 58. * s, cy as f32 - 9.6 * s, sec.title(), 16. * s, color);
}

/// 快捷键页的子页签（ADR 0041）：分段控件——未选中透明（只靠外框让人知道这排可点），
/// 选中项内缩成一个强调色胶囊，悬停项给浅底。三个页签等宽，因此选中态不会让文字跳位。
fn draw_tab(pixmap: &mut Pixmap, panel: &Panel, tab: &super::controls::Tab) {
    let p = panel.palette;
    let s = panel.scale;
    let selected = panel.hotkey_group == tab.group;
    let hovered = panel.tab_hover == Some(tab.group);
    let inset = (super::controls::TAB_INSET as f32 * s) as i32;
    let pill = SelRect {
        x: tab.rect.x + inset,
        y: tab.rect.y + inset,
        w: tab.rect.w - inset * 2,
        h: tab.rect.h - inset * 2,
    };
    if selected {
        rounded_rect(pixmap, pill, 20. * s, p.accent_soft, None);
    } else if hovered {
        rounded_rect(pixmap, pill, 20. * s, p.row_hover, None);
    }
    let size = 15.0 * s;
    let title = tab.group.title();
    let (tw, _) = dwrite::measure(title, &dwrite::FontSpec::new(size));
    let x = tab.rect.x as f32 + (tab.rect.w as f32 - tw) / 2.0;
    let y = tab.rect.y as f32 + (tab.rect.h as f32 - size * 1.2) / 2.0;
    let color = if selected {
        p.accent
    } else if hovered {
        p.text
    } else {
        p.text_dim
    };
    draw_text(pixmap, x, y, title, size, color);
}

/// 右侧内容区顶部节标题。
fn draw_content_header(pixmap: &mut Pixmap, panel: &Panel) {
    let p = panel.palette;
    let s = panel.scale;
    let size = 24.0 * s;
    let x = (super::controls::NAV_W as f32 + super::controls::PAD as f32) * s;
    draw_text(pixmap, x, 19. * s, panel.section.title(), size, p.text);
}

/// 绘制一行：悬停底色 + 标签 + 右侧控件。
fn draw_row(pixmap: &mut Pixmap, panel: &Panel, row: &super::controls::Row, idx: usize) {
    let p = panel.palette;
    let s = panel.scale;
    let hovered = panel.hover == Some(idx);
    // 悬停底色：圆角矩形，比内容外扩 `HOVER_PAD`，四周留出余量（不再紧贴控件）。
    // 按钮行不高亮整行（否则是一条长条），改由按钮自身高亮（见 `link::draw_button`）；
    if hovered && !matches!(row.kind, RowKind::Button) && !super::drop_page::disabled(panel, row.id) {
        rounded_rect(pixmap, row.hover, (6.0 * s) as f32, p.row_hover, None);
    }
    if let RowId::Toolbar(_) | RowId::ToolbarGroup(_) | RowId::Menu(_) = row.id {
        super::toolbar_page::handle(pixmap, panel, row);
    }
    if let RowId::Toolbar(slot) = row.id {
        super::toolbar_page::leading(pixmap, panel, row, slot);
    }
    if let RowId::Menu(a) = row.id {
        let icon = a.icon();
        icon::draw(
            pixmap,
            icon,
            row.rect.x as f32 + 56. * s,
            (row.rect.y + row.rect.h / 2) as f32,
            24. * s,
            p.accent,
        );
    }
    if row.id == RowId::PinColor {
        let [r, g, b] = panel.config.pin_color;
        rounded_rect(
            pixmap,
            super::appearance::swatch(row, s),
            6. * s,
            [r, g, b, 255],
            Some(p.border),
        );
    }
    let size = 16.0 * s;
    let lx = row.rect.x as f32 + row.label_pad as f32;
    // 组头的标签由各自的绘制函数负责，此处不重复绘制
    if !matches!(row.kind, RowKind::Group) {
        // 快捷键单元格（ADR 0041）：标签左、键帽右并排，垂直居中
        let ly = row.rect.y as f32 + (row.rect.h as f32 - size * 1.2) / 2.0;
        draw_text(pixmap, lx, ly, row.label, size, p.text);
        if row.id == RowId::DoubleClick {
            draw_text(
                pixmap,
                (row.control.x + row.control.w) as f32 + 9. * s,
                ly,
                K::DoubleSuffix.text(),
                size,
                p.text,
            );
        }
    }
    match row.kind {
        RowKind::Toggle => super::widgets::draw_toggle(pixmap, panel, row),
        RowKind::Group => super::toolbar_page::draw_group(pixmap, panel, row, hovered),
        RowKind::KeyCap => super::keycap::draw(pixmap, panel, row, hovered),
        RowKind::Readonly => super::widgets::draw_readonly(pixmap, panel, row),
        RowKind::Button => super::link::draw_button(pixmap, panel, row, hovered),
        // OUT-2 / ADR 0041：路径模板输入框、格式 / 同名下拉、预览行
        RowKind::TextInput => super::textbox::draw(pixmap, panel, row),
        RowKind::Select => super::savepage::draw(pixmap, panel, row),
    }
}

/// 经 DirectWrite 栅格化文本（位置为左上角物理像素）；其他绘制模块共用。
pub(super) fn draw_text(pixmap: &mut Pixmap, x: f32, y: f32, text: &str, size: f32, color: [u8; 4]) {
    let spec = dwrite::FontSpec::new(size);
    dwrite::draw(pixmap, Point::new(x, y), text, &spec, color, Transform::identity());
}
