// SPDX-License-Identifier: GPL-3.0-only
//! OUT-5 集成测试。白色合成帧与隐藏覆盖层，避免截取真实桌面或发送全局按键。

use super::{Overlay, quicksave::WM_QUICK_SAVED, toolbar};
use crate::pin::drop;
use crate::settings::{Config, ExistingFile};
use windows::Win32::Foundation::{HINSTANCE, HWND, RECT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

fn overlay(cfg: &Config, hwnd: HWND) -> Overlay {
    let capture = crate::capture::CapturedScreen {
        width: 1024,
        height: 640,
        origin_x: 0,
        origin_y: 0,
        rgba: vec![255; 1024 * 640 * 4],
    };
    let mut overlay = Overlay::new(capture, crate::app::capture_options(cfg)).unwrap();
    overlay.hwnd = hwnd;
    overlay.on_lbutton_down(100, 100);
    overlay.on_mouse_move(500, 300);
    assert!(overlay.bar.is_none());
    overlay.on_lbutton_up();
    overlay
}

fn finish(overlay: &mut Overlay, instance: HINSTANCE) {
    assert!(overlay.quick.pending);
    let mut msg = MSG::default();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !unsafe { PeekMessageW(&mut msg, Some(overlay.hwnd), WM_QUICK_SAVED, WM_QUICK_SAVED, PM_REMOVE) }.as_bool() {
        assert!(std::time::Instant::now() < deadline, "missing save notification");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    overlay.on_quick_saved();
    assert!(!overlay.cancelled && !overlay.quick.pending && !overlay.toast_visible());
    drop::receive(instance, overlay.quick.drop);
}

fn rect(hwnd: HWND) -> RECT {
    let mut r = RECT::default();
    unsafe {
        GetWindowRect(hwnd, &mut r).unwrap();
        assert!(IsWindowVisible(hwnd).as_bool());
        assert_ne!(GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0, 0);
        windows::Win32::Graphics::Gdi::UpdateWindow(hwnd).ok().unwrap();
    }
    r
}

#[test]
#[ignore = "creates temporary topmost thumbnails on an interactive desktop"]
fn drop_capture_and_edited_save() {
    let instance: HINSTANCE = unsafe { GetModuleHandleW(None) }.unwrap().into();
    let hwnd = Overlay::create_window(instance).unwrap();
    let mut cfg = Config::default();
    let dir = std::env::temp_dir().join(format!("snipdrop-flow-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    cfg.quick_save.dir = Some(dir.to_string_lossy().into_owned());
    cfg.quick_save.name = Some("capture".into());
    cfg.quick_save.on_exist = ExistingFile::Overwrite;
    cfg.window_snap = false;
    cfg.color_picker = false;
    let mut help = Overlay::new(
        crate::capture::CapturedScreen {
            width: 1024,
            height: 640,
            origin_x: 0,
            origin_y: 0,
            rgba: vec![255; 1024 * 640 * 4],
        },
        crate::app::capture_options(&cfg),
    )
    .unwrap();
    help.hwnd = hwnd;
    help.prime_hints();
    let icon = help.hints.rect.unwrap();
    assert!(!help.click_help(300, 110));
    assert!(help.click_help(icon.x + 4, icon.y + 4));
    let panel = help.hints.rect.unwrap();
    assert!(panel.w > icon.w && panel.h > icon.h);
    assert!(help.click_help(icon.x + 4, icon.y + 4));
    assert_eq!(help.hints.rect, Some(icon));
    let normal = overlay(&cfg, hwnd);
    assert!(normal.bar.is_some() && !normal.quick.pending);
    cfg.drop.enabled = true;
    let mut instant = overlay(&cfg, hwnd);
    assert!(instant.bar.is_none());
    finish(&mut instant, instance);
    cfg.drop.edit = true;
    cfg.drop.percent = 50.;
    let mut edit = overlay(&cfg, hwnd);
    assert!(edit.bar.is_some() && !edit.quick.pending);
    edit.apply_action(toolbar::Action::Tool(crate::editor::Tool::Rect));
    edit.on_lbutton_down(150, 150);
    edit.on_mouse_move(270, 230);
    edit.on_lbutton_up();
    assert!(!edit.doc.is_empty());
    edit.apply_action(toolbar::Action::Save);
    finish(&mut edit, instance);
    let visible = drop::visible_for_test();
    assert_eq!(visible.len(), 2);
    let a = rect(visible[0].0);
    let b = rect(visible[1].0);
    let work = crate::app::work_area_at(0, 0);
    assert_eq!(
        (a.left, a.top, a.right - a.left, a.bottom - a.top),
        (work.left - 10, work.top - 10, 140, 80)
    );
    assert_eq!(
        (b.left, b.top, b.right - b.left, b.bottom - b.top),
        (a.right - 20 + i32::from(cfg.drop.repulsion), a.top, 220, 120)
    );
    assert_ne!(visible[0].1, visible[1].1);
    for (i, (_, file)) in visible.iter().enumerate() {
        let img = tiny_skia::Pixmap::load_png(file).unwrap();
        assert_eq!((img.width(), img.height()), (400, 200));
        assert_eq!(img.data().iter().any(|&c| c != 255), i == 1);
    }
    unsafe {
        DestroyWindow(visible[0].0).unwrap();
    }
    assert_eq!(rect(visible[1].0).left, work.left - 10);
    drop::dismiss_all();
    assert!(drop::visible_for_test().is_empty());
    for (_, file) in visible {
        std::fs::remove_file(file).unwrap();
    }
    std::fs::remove_dir(dir).unwrap();
    unsafe {
        DestroyWindow(hwnd).unwrap();
    }
}

#[test]
#[ignore = "renders an editor example from the manual"]
fn manual_editor_preview() {
    use crate::editor::Tool;
    use tiny_skia::{Color, Pixmap, Transform};
    let instance = unsafe { GetModuleHandleW(None) }.unwrap().into();
    let hwnd = Overlay::create_window(instance).unwrap();
    let cfg = Config {
        window_snap: false,
        color_picker: false,
        ui_scale: crate::settings::UiScale::P100,
        theme: crate::settings::ThemeSetting::Light,
        ..Default::default()
    };
    let source = Pixmap::load_png("Pictures/drop.png").unwrap();
    let mut canvas = Pixmap::new(1080, 650).unwrap();
    canvas.fill(Color::from_rgba8(201, 192, 218, 255));
    canvas.draw_pixmap(
        100,
        32,
        source.as_ref(),
        &Default::default(),
        Transform::identity(),
        None,
    );
    let capture = crate::capture::CapturedScreen {
        width: 1080,
        height: 650,
        origin_x: 0,
        origin_y: 0,
        rgba: canvas.take(),
    };
    let mut o = Overlay::new(capture, crate::app::capture_options(&cfg)).unwrap();
    o.hwnd = hwnd;
    o.on_lbutton_down(291, 92);
    o.on_mouse_move(964, 321);
    o.on_lbutton_up();
    for (tool, x, y, a, b) in [(Tool::Rect, 844, 210, 961, 253), (Tool::Arrow, 775, 284, 843, 247)] {
        o.apply_action(toolbar::Action::Tool(tool));
        o.on_lbutton_down(x, y);
        o.on_mouse_move(a, b);
        o.on_lbutton_up();
    }
    o.draw_region(super::geometry::SelRect {
        x: 0,
        y: 0,
        w: 1080,
        h: 650,
    });
    super::surface::crop_pixmap(
        &o.display,
        super::geometry::SelRect {
            x: 0,
            y: 32,
            w: 1080,
            h: 390,
        },
    )
    .unwrap()
    .save_png("target/editor.png")
    .unwrap();
    unsafe {
        DestroyWindow(hwnd).unwrap();
    }
}
