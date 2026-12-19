// SPDX-License-Identifier: GPL-3.0-only
//! OUT-5 真实分层窗口、重叠与文件生命周期回归测试。仅创建合成图和独立临时文件。
use super::*;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;

#[test]
#[ignore = "creates temporary layered windows"]
fn drop_overlap_reflow_and_cleanup() {
    let instance = unsafe { GetModuleHandleW(None) }.unwrap().into();
    let dir = std::env::temp_dir().join(format!("snipdrop-clean-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut cfg = DropConfig {
        enabled: true,
        shadow: false,
        rounded: false,
        allow_overlap: true,
        ..Default::default()
    };
    let add = |n, cfg| {
        let path = dir.join(format!("image-{n}.png"));
        let mut img = Pixmap::new(200, 100).unwrap();
        img.fill(tiny_skia::Color::from_rgba8(255, 128, 20, 255));
        img.save_png(&path).unwrap();
        Thumbnail::new(img, path.clone(), 30.).unwrap().enqueue();
        receive(instance, cfg);
        let hwnd = visible_for_test().last().unwrap().0;
        (hwnd, path)
    };
    let rect = |hwnd| {
        let mut r = RECT::default();
        unsafe {
            GetWindowRect(hwnd, &mut r).unwrap();
        }
        r
    };
    let (a, file1) = add(1, cfg);
    let (b, file2) = add(2, cfg);
    moved(a, 120, 85);
    let placed = rect(a);
    let before = rect(b);
    moved(b, placed.left - before.left, placed.top - before.top);
    assert_eq!(rect(b), placed);
    let (c, file3) = add(3, cfg);
    assert_eq!(rect(a), placed);
    cfg.corner = crate::settings::Corner::BottomRight;
    cfg.shadow = true;
    cfg.rounded = true;
    configure(cfg);
    assert_eq!(rect(a).left, placed.left - 10);
    assert_eq!(rect(b), rect(a));
    assert_ne!(rect(c).left, placed.left);
    cfg.allow_overlap = false;
    cfg.repulsion = 16;
    configure(cfg);
    assert_ne!(rect(a), rect(b));
    let before = rect(b);
    let source = rect(a);
    let dx = before.left - source.left;
    let dy = before.top - source.top;
    repel::push(a, dx, dy);
    assert_ne!(rect(b), before);
    // 取消拖动时恢复被临时挤开的图。
    reflow();
    assert_eq!(rect(b), before);
    repel::push(a, dx, dy);
    moved(a, dx, dy);
    assert_eq!(rect(a), before);
    let after = rect(b);
    assert!(after.left.abs_diff(before.left) >= 60 + 16 || after.top.abs_diff(before.top) >= 30 + 16);
    cfg.allow_overlap = true;
    configure(cfg);
    repel::push(a, after.left - before.left, after.top - before.top);
    assert_eq!(rect(b), after);
    unsafe {
        SendMessageW(a, WM_RBUTTONUP, Some(WPARAM(0)), Some(LPARAM(0)));
    }
    assert!(!file1.exists());
    assert!(file2.exists() && file3.exists());
    let mut app = crate::app::App {
        config: crate::settings::Config::default(),
        hwnd: HWND::default(),
        hinstance: instance,
        settings_open: false,
        tray_retry: 0,
        pin_edit_target: None,
    };
    app.handle_hotkey(crate::app::ID_HOTKEY_CLEAR_DROP);
    assert_eq!(visible_for_test().len(), 2);
    app.config.hotkey.clear_drop_key = 0x78;
    app.handle_hotkey(crate::app::ID_HOTKEY_CLEAR_DROP);
    assert!(visible_for_test().is_empty());
    assert!(!file2.exists() && !file3.exists());
    cfg.keep_files = true;
    let (d, file4) = add(4, cfg);
    let (_, file5) = add(5, cfg);
    unsafe {
        SendMessageW(d, WM_RBUTTONUP, Some(WPARAM(0)), Some(LPARAM(0)));
    }
    clear();
    assert!(visible_for_test().is_empty());
    for file in [file4, file5] {
        std::fs::remove_file(file).unwrap();
    }
    std::fs::remove_dir(dir).unwrap();
}
