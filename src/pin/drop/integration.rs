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
        min_edge: 0,
        animate_close: false,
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
        Thumbnail::new(img, path.clone(), cfg).unwrap().enqueue();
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
    let affinity = |id| {
        let mut flags = 0;
        unsafe {
            GetWindowDisplayAffinity(id, &mut flags).unwrap();
        }
        flags
    };
    assert_eq!(affinity(a), WDA_EXCLUDEFROMCAPTURE.0);
    cfg.capturable = true;
    configure(cfg);
    assert_eq!(affinity(a), WDA_NONE.0);
    assert_eq!(affinity(b), WDA_NONE.0);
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
    close::request(a);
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
    close::request(d);
    clear();
    assert!(visible_for_test().is_empty());
    for file in [file4, file5] {
        std::fs::remove_file(file).unwrap();
    }
    // 真实分层窗口验证：悬停后按下再松开，与菜单关闭走同一项文件策略。
    for (i, button, keep, animated) in [(6, true, false, false), (7, true, true, true), (8, false, false, true)] {
        cfg.animate_close = animated;
        cfg.keep_files = keep;
        cfg.min_edge = 120;
        cfg.enlarge = true;
        cfg.enlarge_edge = 240;
        cfg.shadow = true;
        let (hwnd, path) = add(i, cfg);
        let r = rect(hwnd);
        assert_eq!((r.right - r.left, r.bottom - r.top), (260, 140));
        let send = |msg| unsafe { SendMessageW(hwnd, msg, Some(WPARAM(0)), Some(LPARAM(26 | (26 << 16)))) };
        send(WM_MOUSEMOVE);
        WINDOWS.with_borrow(|list| assert!(list[0].1.frame.unwrap().hit(26, 26)));
        send(0x02a3);
        WINDOWS.with_borrow(|list| assert!(!list[0].1.frame.unwrap().hover));
        if button {
            send(WM_MOUSEMOVE);
            send(WM_LBUTTONDOWN);
            assert!(path.exists());
            send(WM_LBUTTONUP);
        } else {
            close::request(hwnd);
        }
        if animated {
            assert!(close::closing(hwnd));
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
            let mut shrunk = false;
            while close::closing(hwnd) {
                assert!(std::time::Instant::now() < deadline, "close timer did not finish");
                let mut msg = MSG::default();
                unsafe {
                    if PeekMessageW(&mut msg, Some(hwnd), WM_TIMER, WM_TIMER, PM_REMOVE).as_bool() {
                        DispatchMessageW(&msg);
                        if IsWindow(Some(hwnd)).as_bool() {
                            let mid = rect(hwnd);
                            shrunk |= mid.right - mid.left < 260 && mid.left > r.left;
                        }
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            assert!(shrunk);
        }
        assert!(visible_for_test().is_empty());
        assert_eq!(path.exists(), keep);
        if keep {
            std::fs::remove_file(path).unwrap();
        }
    }
    cfg.keep_files = true;
    cfg.animate_close = true;
    cfg.corner = crate::settings::Corner::TopLeft;
    let (a, source) = add(9, cfg);
    let (b, last) = add(10, cfg);
    let initial = rect(a);
    let point = LPARAM(((initial.left + 60) & 65535) as isize | (((initial.top + 55) as isize) << 16));
    actions::wheel(a, 120, point);
    let larger = rect(a);
    assert!(larger.right - larger.left > initial.right - initial.left);
    actions::wheel(a, -120, point);
    moved(a, 100, 200);
    actions::arrange();
    assert_eq!(rect(a), initial);
    assert!(rect(b).left > rect(a).left);
    let (_, _, w, h, mut pm) = edit::read(a).unwrap();
    assert_eq!((w, h), (200, 100));
    assert!(edit::visibility(a, false));
    pm.fill(tiny_skia::Color::WHITE);
    edit::apply(a, pm);
    let edited = visible_for_test()[0].1.clone();
    assert_ne!(edited, source);
    assert!(source.exists() && edited.exists());
    assert_eq!(rect(a), initial);
    clear();
    assert!(close::closing(a) && close::closing(b));
    std::thread::sleep(std::time::Duration::from_millis(220));
    close::tick(a);
    close::tick(b);
    assert!(visible_for_test().is_empty());
    for path in [source, last, edited] {
        std::fs::remove_file(path).unwrap();
    }
    std::fs::remove_dir(dir).unwrap();
}
