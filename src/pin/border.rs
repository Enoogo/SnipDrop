// SPDX-License-Identifier: GPL-3.0-only
//! PIN-3 装饰边框在缩放后绘制，保持物理像素宽度，不参与导出。
use tiny_skia::Pixmap;
use windows::Win32::{Foundation::HWND, UI::WindowsAndMessaging::*};
thread_local! {
    static STYLE:std::cell::Cell<(u32,[u8;3],bool)>=const{std::cell::Cell::new((1,[30,144,255],true))};
}
pub(super) fn pad() -> u32 {
    STYLE.get().0
}
pub(super) fn capturable() -> bool {
    STYLE.get().2
}
pub(super) fn capture(hwnd: HWND, allow: bool) {
    unsafe {
        let _ = SetWindowDisplayAffinity(hwnd, if allow { WDA_NONE } else { WDA_EXCLUDEFROMCAPTURE });
    }
}
pub(super) fn configure(cfg: &crate::settings::Config) {
    let style = (cfg.pin_width.clamp(1, 32) as u32, cfg.pin_color, cfg.pin_capturable);
    let old = STYLE.replace(style);
    let handles = super::pins().clone();
    for h in handles {
        let hwnd = HWND(h as *mut _);
        if old.2 != style.2 {
            capture(hwnd, style.2);
        }
        if let Some(win) = unsafe { super::dib::pin_from(hwnd) }
            && ((win.pad > 0) != cfg.pin_border || cfg.pin_border && (old.0 != style.0 || old.1 != style.1))
        {
            win.toggle_border(cfg.pin_border);
        }
    }
}
pub(super) fn with_border(src: &Pixmap, on: bool) -> Option<Pixmap> {
    if !on {
        return Some(src.clone());
    }
    let (p, [r, g, b], _) = STYLE.get();
    let (w, h) = (src.width(), src.height());
    let ow = w + 2 * p;
    let mut out = Pixmap::new(ow, h + 2 * p)?;
    out.fill(tiny_skia::Color::from_rgba8(r, g, b, 255));
    for (y, row) in src.data().chunks_exact(w as usize * 4).enumerate() {
        let off = ((y + p as usize) * ow as usize + p as usize) * 4;
        out.data_mut()[off..off + row.len()].copy_from_slice(row);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tiny_skia::Color;

    #[test]
    fn off_returns_same_size() {
        let mut p = Pixmap::new(4, 4).unwrap();
        p.fill(Color::from_rgba8(10, 20, 30, 255));
        let out = with_border(&p, false).unwrap();
        assert_eq!((out.width(), out.height()), (4, 4));
    }

    #[test]
    fn border_expands_and_frames_content() {
        let mut p = Pixmap::new(8, 8).unwrap();
        p.fill(Color::from_rgba8(200, 100, 50, 255));
        let out = with_border(&p, true).unwrap();
        assert_eq!((out.width(), out.height()), (10, 10));
        let d = out.data();
        // 外圈四条边是蓝色
        for pos in [0usize, 9, 9 * 10, 9 * 10 + 9] {
            let o = pos * 4;
            assert_eq!(&d[o..o + 4], &[0x1E, 0x90, 0xFF, 255], "边框角 (pos {pos}) 应为蓝");
        }
        let side = 5 * 10 + 0; // 左边中点
        assert_eq!(&d[side * 4..side * 4 + 4], &[0x1E, 0x90, 0xFF, 255]);
        // 内容中心保持原色
        let cx = (1 + 4) * 10 + (1 + 4);
        assert_eq!(d[cx * 4 + 3], 255);
        assert_eq!(d[cx * 4], 200); // R
    }

    #[test]
    fn transparent_content_still_framed() {
        let mut p = Pixmap::new(8, 8).unwrap();
        p.fill(tiny_skia::Color::TRANSPARENT);
        let out = with_border(&p, true).unwrap();
        // 边框仍在，内容区透明
        let d = out.data();
        assert_eq!(&d[0..4], &[0x1E, 0x90, 0xFF, 255]);
        let cx = 5 * 10 + 5;
        assert_eq!(d[cx * 4 + 3], 0);
    }
}

#[test]
#[ignore = "creates temporary layered pins"]
fn drop_pin_geometry_capture_and_reset() {
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    let instance = unsafe { GetModuleHandleW(None) }.unwrap().into();
    let mut cfg = crate::settings::Config::default();
    let mut img = Pixmap::new(160, 100).unwrap();
    img.fill(tiny_skia::Color::WHITE);
    let hwnd = super::create(img, instance, cfg.pin_position, Some((120, 110)), true).unwrap();
    let check = |expected| {
        let mut flags = 0;
        unsafe {
            GetWindowDisplayAffinity(hwnd, &mut flags).unwrap();
        }
        assert_eq!(flags, expected);
    };
    check(WDA_NONE.0);
    cfg.pin_capturable = false;
    cfg.pin_width = 4;
    cfg.pin_color = [22, 84, 198];
    configure(&cfg);
    check(WDA_EXCLUDEFROMCAPTURE.0);
    let win = unsafe { super::dib::pin_from(hwnd) }.unwrap();
    assert_eq!(win.pad, 4);
    assert_eq!(&win.scaled.data()[..4], &[22, 84, 198, 255]);
    win.rescale_preview(2.);
    assert_eq!(win.export_content().unwrap().width(), 320);
    unsafe {
        SetWindowPos(hwnd, None, 300, 200, 0, 0, SWP_NOZORDER | SWP_NOSIZE | SWP_NOACTIVATE).unwrap();
    }
    win.reset();
    assert_eq!(win.content_screen_rect(), (124, 114, 160, 100));
    cfg.pin_border = false;
    configure(&cfg);
    assert_eq!(unsafe { super::dib::pin_from(hwnd) }.unwrap().pad, 0);
    unsafe {
        DestroyWindow(hwnd).unwrap();
    }
    configure(&crate::settings::Config::default());
}
