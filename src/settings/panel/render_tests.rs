// SPDX-License-Identifier: GPL-3.0-only
//! 设置面板的**离屏渲染**测试（ADR 0041）：真把一页画到像素图上再断言，
//! 抓「控件画了但被后画的东西盖住」这类只有肉眼才能发现的错位。
//!
//! 背景：页签文字被分段控件的容器底盖掉过一次（绘制顺序写反），
//! 只查几何的测试全绿、界面却是空的。这里用颜色种类数 / 墨水量兜住这类回归。
//! 设 `SNIPDROP_PANEL_DUMP=1` 会把每页 PNG 落到临时目录，便于人眼核对。

use super::draw::render;
use super::{Panel, Section};
use crate::settings::panel::controls::{Item, KeyGroup, Layout, RowKind, W as PANEL_W};

/// 构造一个不依赖窗口的 `Panel`（仅用于离屏渲染）。
fn panel_for_test(section: Section, theme: crate::theme::Theme, group: KeyGroup) -> Panel {
    let mut p = Panel::for_test(section, theme);
    p.hotkey_group = group;
    p
}

/// 真渲染一页；`SNIPDROP_PANEL_DUMP` 时落盘 PNG。
fn paint(panel: &Panel) -> (tiny_skia::Pixmap, Layout) {
    let layout = panel.layout();
    let mut pm = tiny_skia::Pixmap::new(PANEL_W as u32, layout.height as u32).expect("画布");
    render(&mut pm, panel, &layout);
    if std::env::var_os("SNIPDROP_PANEL_DUMP").is_some() {
        let path = std::env::temp_dir().join(format!(
            "snipdrop-panel-{:?}-{:?}.png",
            panel.section, panel.hotkey_group
        ));
        std::fs::write(&path, pm.encode_png().expect("png")).ok();
        eprintln!("已输出 {path:?}");
    }
    (pm, layout)
}

/// 与面板底色的「距离」（用来判墨水）。
fn ink_of(pm: &tiny_skia::Pixmap, rect: crate::overlay::geometry::SelRect, bg: [u8; 4]) -> usize {
    let mut count = 0;
    for y in rect.y.max(0)..(rect.y + rect.h).max(0) {
        for x in rect.x.max(0)..(rect.x + rect.w).max(0) {
            let (Ok(xu), Ok(yu)) = (u32::try_from(x), u32::try_from(y)) else {
                continue;
            };
            if xu >= pm.width() || yu >= pm.height() {
                continue;
            }
            let px = pm.pixel(xu, yu).expect("像素");
            let d = (px.red() as i32 - bg[0] as i32).abs()
                + (px.green() as i32 - bg[1] as i32).abs()
                + (px.blue() as i32 - bg[2] as i32).abs();
            if d > 30 {
                count += 1;
            }
        }
    }
    count
}

/// 回归：页签文字必须看得见——分段控件的容器底不能画在 `Tab` 之后。
/// 判据：页签内缩区域的**颜色种类数** ≥ 3（背景 + 胶囊 + 文字 + 抗锯齿）；
/// 被不透明底盖住时里面只剩一种颜色。
#[test]
fn hotkey_tabs_text_is_visible() {
    for theme in [crate::theme::Theme::Light, crate::theme::Theme::Dark] {
        for group in KeyGroup::ALL {
            let panel = panel_for_test(Section::Hotkeys, theme, group);
            let (pm, layout) = paint(&panel);
            let mut checked = 0;
            for item in &layout.items {
                let Item::Tab(tab) = item else { continue };
                let inset = (crate::settings::panel::controls::TAB_INSET as f32 * panel.scale) as i32;
                let mut colors = std::collections::BTreeSet::new();
                for y in (tab.rect.y + inset)..(tab.rect.y + tab.rect.h - inset) {
                    for x in (tab.rect.x + inset)..(tab.rect.x + tab.rect.w - inset) {
                        let (Ok(xu), Ok(yu)) = (u32::try_from(x), u32::try_from(y)) else {
                            continue;
                        };
                        let px = pm.pixel(xu, yu).expect("像素");
                        colors.insert((px.red(), px.green(), px.blue()));
                    }
                }
                assert!(
                    colors.len() >= 3,
                    "{theme:?} 下 {:?} 页签看不到文字（区域内只有 {} 种颜色）",
                    tab.group,
                    colors.len()
                );
                checked += 1;
            }
            assert_eq!(checked, KeyGroup::ALL.len(), "页签不全");
        }
    }
}

#[test]
fn conditional_controls_and_numeric_inputs() {
    use super::{controls::RowId::*, drop_page::disabled};
    let mut p = Panel::for_test(Section::General, crate::theme::Theme::Light);
    p.config.window_snap = false;
    assert!(disabled(&p, ControlSnap));
    assert!(!disabled(&p, WheelMode));
    p.section = Section::Appearance;
    p.config.pin_border = false;
    assert!(disabled(&p, PinColor) && disabled(&p, PinWidth));
    assert!(!disabled(&p, PinCapture));
    p.config.pin_border = true;
    for (id, value) in [(PinColor, "#4800cd"), (PinWidth, "3"), (DropTimeout, "0")] {
        if id == DropTimeout {
            p.section = Section::Drop;
        }
        super::textbox::begin(&mut p, id);
        p.editing.as_mut().unwrap().insert_str(value);
        super::textbox::commit(&mut p);
    }
    assert_eq!(p.config.pin_color, [72, 0, 205]);
    assert_eq!(p.config.pin_width, 3);
    assert_eq!(p.config.drop.timeout_ms, 0);
    p.config.drop.enabled = false;
    assert!(disabled(&p, DropTimeout) && disabled(&p, DropSlide));
    assert!(!disabled(&p, PinCapture));
}

#[test]
#[ignore = "uses mouse capture on a hidden test window"]
fn toolbar_pointer_capture_scroll_reorder_and_cancel() {
    use super::{controls::toolbar_layout as list, reorder, window};
    use crate::settings::{ToolbarGroup as G, ToolbarSlot as S};
    use windows::Win32::{System::LibraryLoader::GetModuleHandleW, UI::WindowsAndMessaging::*};
    let mut panel = Panel::for_test(Section::Toolbar, crate::theme::Theme::Light);
    let instance = unsafe { GetModuleHandleW(None) }.unwrap().into();
    panel.hwnd = window::create_window(instance, &mut panel).unwrap();
    let scale = panel.scale;
    let handle = (225. * scale) as i32;
    let coords = |x: i32, i: i32| {
        ((list::top(scale) + list::row_h(scale) * i + list::row_h(scale) / 2) as isize) << 16 | x as isize
    };
    let down = |p: &mut Panel, i| assert!(reorder::message(p, WM_LBUTTONDOWN, 0, coords(handle, i)));
    let up = |p: &mut Panel, i| assert!(reorder::message(p, WM_LBUTTONUP, 0, coords(handle, i)));
    assert!(!reorder::message(
        &mut panel,
        WM_LBUTTONDOWN,
        0,
        coords((320. * scale) as i32, 1)
    ));
    down(&mut panel, 1);
    reorder::message(&mut panel, WM_MOUSEMOVE, 0, coords(handle, 4));
    reorder::message(&mut panel, WM_KEYDOWN, 0x1b, 0);
    assert!(!panel.config_dirty);
    down(&mut panel, 1);
    up(&mut panel, 3);
    assert_eq!(panel.config.toolbar.slots(G::Tools)[2], S::Move);
    assert!(panel.config_dirty);
    down(&mut panel, 0);
    for _ in 0..8 {
        reorder::message(&mut panel, WM_MOUSEWHEEL, (-120i16 as u16 as usize) << 16, 0);
    }
    up(&mut panel, 10);
    assert_eq!(panel.config.toolbar.groups()[4], G::Tools);
    assert!(panel.config.toolbar.hidden.is_empty());
    let (track, thumb) = reorder::scrollbar(&panel);
    let pos = |y| ((y as isize) << 16) | track.x as isize;
    assert!(reorder::message(&mut panel, WM_LBUTTONDOWN, 0, pos(thumb.y + 5)));
    assert!(reorder::message(&mut panel, WM_LBUTTONUP, 0, pos(track.y)));
    assert_eq!(panel.reorder.offset, 0);
    unsafe {
        DestroyWindow(panel.hwnd).unwrap();
    }
}

/// 回归：快捷键行「标签左、键帽右」两边都必须有墨迹（标签没画 / 键帽文字没画都要红）。
#[test]
fn keycap_cells_paint_label_and_caps() {
    let panel = panel_for_test(Section::Hotkeys, crate::theme::Theme::Dark, KeyGroup::Output);
    let (pm, layout) = paint(&panel);
    let bg = panel.palette.bg;
    let mut n = 0;
    for item in &layout.items {
        let Item::Row(r) = item else { continue };
        if r.kind != RowKind::KeyCap {
            continue;
        }
        n += 1;
        let label_rect = crate::overlay::geometry::SelRect {
            x: r.rect.x + r.label_pad,
            y: r.rect.y + r.label_pad / 2,
            w: r.control.x - (r.rect.x + r.label_pad),
            h: r.rect.h - r.label_pad,
        };
        assert!(
            ink_of(&pm, label_rect, bg) > 10,
            "{:?} 的标签没画出来（{label_rect:?}）",
            r.id
        );
        assert!(
            ink_of(&pm, r.control, bg) > 10,
            "{:?} 的键帽文字没画出来（{:?}）",
            r.id,
            r.control
        );
    }
    assert!(n > 0, "输出组应有键帽行");
}

/// 回归：下拉展开后列表真的画出来了，且盖在行之上（ADR 0041：
/// 「看着像下拉就得是下拉」，不能再是点击循环切换）。
#[test]
fn save_page_paints_open_dropdown() {
    use crate::settings::panel::controls::RowId;
    for theme in [crate::theme::Theme::Light, crate::theme::Theme::Dark] {
        let mut panel = panel_for_test(Section::Save, theme, KeyGroup::Capture);
        panel.open_select = Some(RowId::QuickFormat);
        let (pm, layout) = paint(&panel);
        let list =
            crate::settings::panel::savepage::list_rect(&panel, &layout, RowId::QuickFormat).expect("应有列表矩形");
        // 列表里应有文字与选中项底色（不只是一种颜色）
        let bg = panel.palette.bg;
        assert!(ink_of(&pm, list, bg) > 100, "{theme:?} 下拉列表看不出内容：{list:?}");
        let mut colors = std::collections::BTreeSet::new();
        for y in list.y..(list.y + list.h) {
            for x in list.x..(list.x + list.w) {
                let (Ok(xu), Ok(yu)) = (u32::try_from(x), u32::try_from(y)) else {
                    continue;
                };
                let px = pm.pixel(xu, yu).expect("像素");
                colors.insert((px.red(), px.green(), px.blue()));
            }
        }
        assert!(
            colors.len() >= 4,
            "{theme:?} 列表应含底色/边框/文字/选中底：{} 种",
            colors.len()
        );
    }
}

/// 长截图日志那一行（SYS-9 / ADR 0046）渲染过一遍：标签与按钮都得有墨。
/// 「新加一行但忘了画」是 `RowKind` 分支漏掉的典型症状（整行空白）。
#[test]
fn general_page_paints_log_folder_row() {
    use crate::overlay::geometry::SelRect;
    use crate::settings::panel::controls::RowId;
    for theme in [crate::theme::Theme::Light, crate::theme::Theme::Dark] {
        let panel = panel_for_test(Section::General, theme, KeyGroup::Capture);
        let (pm, layout) = paint(&panel);
        let bg = panel.palette.bg;
        let row = layout
            .items
            .iter()
            .find_map(|it| match it {
                Item::Row(r) if r.id == RowId::OpenLogFolder => Some(r),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{theme:?} 通用页应有「打开日志文件夹」行"));
        let label_rect = SelRect {
            x: row.rect.x + row.label_pad,
            y: row.rect.y,
            w: row.control.x - (row.rect.x + row.label_pad),
            h: row.rect.h,
        };
        assert!(
            ink_of(&pm, label_rect, bg) > 10,
            "{theme:?} 日志行标签没画出来：{label_rect:?}"
        );
        let btn = crate::settings::panel::link::button_rect(&panel, row);
        assert!(
            ink_of(&pm, btn, bg) > 10,
            "{theme:?}「打开日志文件夹」按钮没画出来：{btn:?}"
        );
    }
}

/// 保存页渲染过一遍（OUT-2 / ADR 0041）：**文件名输入框**里有模板文本、
/// **保存位置**行有目录文本、**预览**行有完整路径——三者都必须真有墨迹。
#[test]
fn save_page_paints_dir_name_and_preview() {
    use crate::settings::panel::controls::RowId;
    for theme in [crate::theme::Theme::Light, crate::theme::Theme::Dark] {
        let panel = panel_for_test(Section::Save, theme, KeyGroup::Capture);
        let (pm, layout) = paint(&panel);
        let bg = panel.palette.bg;
        let control_of = |want: RowId| {
            layout
                .items
                .iter()
                .find_map(|it| match it {
                    Item::Row(r) if r.id == want => Some(r.control),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{want:?} 行不存在"))
        };
        let name_box = control_of(RowId::QuickName);
        assert!(
            ink_of(&pm, name_box, bg) > 50,
            "{theme:?} 文件名框里看不到模板文本：{name_box:?}"
        );
        let dir_box = control_of(RowId::QuickDir);
        assert!(
            ink_of(&pm, dir_box, bg) > 20,
            "{theme:?} 保存位置行看不到目录：{dir_box:?}"
        );
        let preview_box = control_of(RowId::QuickPreview);
        assert!(
            ink_of(&pm, preview_box, bg) > 20,
            "{theme:?} 预览行看不到路径：{preview_box:?}"
        );
    }
}

/// 通用页的「语言」行（I18N-1 / ADR 0047）必须真的画出下拉胶囊与当前语言名。
/// 回归背景：这一行原来是最右侧的只读文字，改成 `RowKind::Select` 后，
/// `savepage::draw` 的 match 漏了它 —— 整行右侧空白，几何测试却全绿。
#[test]
fn general_page_paints_language_select() {
    use crate::settings::panel::controls::RowId;
    for theme in [crate::theme::Theme::Light, crate::theme::Theme::Dark] {
        let panel = panel_for_test(Section::General, theme, KeyGroup::Capture);
        let (pm, layout) = paint(&panel);
        let bg = panel.palette.bg;
        let row = layout
            .items
            .iter()
            .find_map(|it| match it {
                Item::Row(r) if r.id == RowId::Lang => Some(r),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{theme:?} 通用页应有「语言」行"));
        assert_eq!(row.kind, RowKind::Select, "语言行应走下拉");
        assert!(
            ink_of(&pm, row.control, bg) > 30,
            "{theme:?} 语言行右侧空白：控件区没画出下拉（{:?}）",
            row.control
        );
    }
}

#[test]
fn drop_controls_render_and_respect_master_switch() {
    use super::controls::RowId;
    for theme in [crate::theme::Theme::Light, crate::theme::Theme::Dark] {
        let mut p = panel_for_test(Section::Drop, theme, KeyGroup::Capture);
        p.config.drop.enabled = false;
        let (off, layout) = paint(&p);
        let point = |id| {
            layout
                .items
                .iter()
                .find_map(|it| match it {
                    Item::Row(r) if r.id == id => Some((r.control.x + 5, r.control.y + 5)),
                    _ => None,
                })
                .unwrap()
        };
        let (x, y) = point(RowId::DropEdit);
        p.on_click(x, y);
        assert!(!p.config.drop.edit);
        let (sx, sy) = point(RowId::DropScale);
        p.on_click(sx, sy);
        assert!(p.editing.is_none());
        let (mx, my) = point(RowId::DropEnabled);
        p.on_click(mx, my);
        p.on_click(x, y);
        assert!(p.config.drop.enabled && p.config.drop.edit);
        p.on_click(sx, sy);
        assert!(p.editing.is_some());
        p.editing.as_mut().unwrap().insert_str("37.5%");
        let name = p.config.quick_save.name.clone();
        super::textbox::commit(&mut p);
        assert_eq!(p.config.drop.percent, 37.5);
        assert_eq!(p.config.quick_save.name, name);
        let (on, _) = paint(&p);
        assert_ne!(off.data(), on.data());
        for item in &layout.items {
            if let Item::Row(row) = item {
                assert!(ink_of(&on, row.control, p.palette.bg) > 10);
            }
        }
    }
}

#[test]
fn drop_fields_edit_independently() {
    use super::controls::RowId::*;
    let mut p = panel_for_test(Section::Drop, crate::theme::Theme::Light, KeyGroup::Drop);
    p.config.drop.enabled = false;
    p.config.drop.enlarge = false;
    let row = |id| {
        p.layout()
            .items
            .into_iter()
            .find_map(|it| match it {
                Item::Row(r) if r.id == id => Some(r.control),
                _ => None,
            })
            .unwrap()
    };
    let rows = [
        DropEnabled,
        DropRounded,
        DropRadius,
        DropSpeed,
        DropSlowTime,
        DropKeep,
        DropShadow,
        DropCorner,
        DropOrder,
        DropOverlap,
        DropRepulsion,
        DropMinEdge,
        DropEnlarge,
        DropEnlargeEdge,
        DropAnimate,
    ]
    .map(row);
    let click = |p: &mut Panel, i: usize| p.on_click(rows[i].x + 3, rows[i].y + 3);
    click(&mut p, 0);
    assert!(p.config.drop.shadow && p.config.drop.rounded && !p.config.drop.allow_overlap);
    click(&mut p, 9);
    click(&mut p, 10);
    assert!(p.editing.is_none());
    click(&mut p, 9);
    click(&mut p, 1);
    click(&mut p, 2);
    assert!(p.editing.is_none());
    click(&mut p, 1);
    for (i, value) in [(2, "15"), (3, "24"), (4, "750"), (3, "0"), (4, "-1"), (10, "17")] {
        click(&mut p, i);
        p.editing.as_mut().unwrap().insert_str(value);
        super::textbox::commit(&mut p);
    }
    click(&mut p, 5);
    click(&mut p, 6);
    assert!(!p.config.drop.shadow);
    click(&mut p, 6);
    for (i, id, n) in [(7, DropCorner, 3), (8, DropOrder, 1)] {
        click(&mut p, i);
        let list = super::savepage::list_rect(&p, &p.layout(), id).unwrap();
        p.on_click(list.x + 9, list.y + 12 + n * 30);
    }
    click(&mut p, 13);
    assert!(p.editing.is_none());
    click(&mut p, 12);
    for (i, v) in [(11, "80"), (13, "180"), (13, "0")] {
        click(&mut p, i);
        p.editing.as_mut().unwrap().insert_str(v);
        super::textbox::commit(&mut p);
    }
    click(&mut p, 14);
    let d = p.config.drop;
    assert!(d.enlarge && !d.animate_close);
    assert_eq!((d.min_edge, d.enlarge_edge), (80, 180));
    assert_eq!((d.radius, d.speed_px_s, d.slow_ms), (15, 0, 750));
    assert_eq!(d.percent, 30.);
    assert_eq!(d.repulsion, 17);
    assert!(d.keep_files && d.shadow && d.rounded && d.vertical_first);
    assert_eq!(d.corner, crate::settings::Corner::BottomRight);
}

#[test]
#[ignore = "writes synthetic panel renders to the build directory, run on its own"]
fn localized_panel_previews() {
    use crate::i18n::{self, Lang};
    let prev = i18n::current();
    for lang in Lang::ALL {
        i18n::set_current(lang);
        for section in Section::ALL {
            for group in KeyGroup::ALL {
                let mut p = panel_for_test(section, crate::theme::Theme::Light, group);
                p.config.drop.enabled = true;
                p.config.drop.rounded = true;
                p.config.quick_save.dir = Some(r"D:\SnipDrop\Temp".into());
                if section == Section::Appearance {
                    p.config.accent = crate::theme::DEFAULT_ACCENT;
                    p.palette = crate::theme::colors(crate::theme::Theme::Dark, p.config.accent);
                    p.config.theme = crate::settings::ThemeSetting::Dark;
                }
                if section == Section::General {
                    p.open_select = Some(super::controls::RowId::WheelMode);
                }
                if section == Section::Drop {
                    let (pm, _) = paint(&p);
                    pm.save_png(format!("target/drop-{lang:?}-default.png")).unwrap();
                    p.config.drop.enlarge = true;
                }
                let (pm, _) = paint(&p);
                pm.save_png(format!("target/panel-{lang:?}-{section:?}-{group:?}.png"))
                    .unwrap();
                if section != Section::Hotkeys {
                    break;
                }
            }
        }
    }
    i18n::set_current(prev);
}

#[test]
fn theme_and_double_click_change_from_dropdown() {
    use super::controls::RowId;
    use crate::settings::{DoubleClickAction, ThemeSetting};
    for (sec, id) in [
        (Section::General, RowId::DoubleClick),
        (Section::Appearance, RowId::Theme),
    ] {
        let mut p = Panel::for_test(sec, crate::theme::Theme::Light);
        let layout = p.layout();
        let row = layout
            .items
            .iter()
            .find_map(|it| match it {
                Item::Row(r) if r.id == id => Some(r),
                _ => None,
            })
            .unwrap();
        assert_eq!(row.kind, RowKind::Select);
        if id == RowId::DoubleClick {
            assert!(row.control.x + row.control.w < row.rect.x + row.rect.w - 120);
        }
        for i in [1, 0, 2] {
            p.on_click(row.control.x + row.control.w - 8, row.rect.y + 20);
            assert_eq!(p.open_select, Some(id));
            let list = super::savepage::list_rect(&p, &layout, id).unwrap();
            p.on_click(list.x + 12, list.y + 14 + i * 30);
            assert!(p.open_select.is_none());
            if id == RowId::Theme {
                assert_eq!(
                    p.config.theme,
                    [ThemeSetting::Follow, ThemeSetting::Dark, ThemeSetting::Light][i as usize]
                );
            } else {
                assert_eq!(
                    p.config.double_click_action,
                    if i == 1 {
                        DoubleClickAction::Pin
                    } else {
                        DoubleClickAction::Copy
                    }
                );
                if i == 0 {
                    break;
                }
            }
            assert!(p.config_dirty);
        }
    }
}
