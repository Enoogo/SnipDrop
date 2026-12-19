// SPDX-License-Identifier: GPL-3.0-only
//! SYS-5 关于与仓库入口。
use super::{Panel, controls::Section, draw::draw_text};
use crate::{
    i18n::SettingsKey as K,
    overlay::{
        geometry::{SelRect, in_rect},
        shape::rounded_rect,
    },
    render::{
        icon,
        text::{FontSpec, measure},
    },
};
use tiny_skia::Pixmap;
use windows::{
    Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    core::{HSTRING, w},
};

const REPO: &str = "https://github.com/Enoogo/SnipDrop";
const BODY: f32 = 16.;
const LINKS: [(&str, &str, f32); 2] = [
    (
        "GNU GPL v3.0 only",
        "https://github.com/Enoogo/SnipDrop/blob/main/LICENSE",
        391.,
    ),
    ("github.com/Enoogo/SnipDrop", REPO, 451.),
];

fn bounds(panel: &Panel, label: &str, top: f32, size: f32) -> SelRect {
    let s = panel.scale;
    let width = (measure(label, &FontSpec::new(size * s)).0 + 36. * s).ceil() as i32;
    SelRect {
        x: (panel.nav_w() + panel.content_w() - (8. * s) as i32 - width) / 2,
        y: (top * s) as i32,
        w: width,
        h: ((size * 1.2 + 20.) * s) as i32,
    }
}

pub(super) fn draw(pm: &mut Pixmap, panel: &Panel) {
    if panel.section != Section::About {
        return;
    }
    let (s, p) = (panel.scale, panel.palette);
    let center = (panel.nav_w() + panel.content_w()) as f32 / 2. - 4. * s;
    icon::logo(pm, center - 78. * s, 83. * s, 156. * s);
    for (label, y, size, color) in [
        (K::AboutAppName.text(), 245., 36., p.text),
        (concat!("v", env!("CARGO_PKG_VERSION")), 304., 18., p.text_dim),
        (K::AboutCopyright.text(), 351., BODY, p.text_dim),
        (LINKS[0].0, LINKS[0].2, BODY, p.accent),
        (LINKS[1].0, LINKS[1].2, BODY, p.on_accent),
    ] {
        let r = bounds(panel, label, y, size);
        if label == LINKS[1].0 {
            rounded_rect(pm, r, r.h as f32 / 2., p.accent, None);
        }
        draw_text(pm, r.x as f32 + 18. * s, r.y as f32 + 10. * s, label, size * s, color);
    }
}

pub(super) fn click(panel: &Panel, x: i32, y: i32) -> bool {
    if panel.section != Section::About {
        return false;
    }
    for (label, url, top) in LINKS {
        if in_rect(bounds(panel, label, top, BODY), x, y) {
            unsafe {
                let _ = ShellExecuteW(
                    Some(panel.hwnd),
                    w!("open"),
                    &HSTRING::from(url),
                    None,
                    None,
                    SW_SHOWNORMAL,
                );
            }
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn about_links_are_readable_and_separate() {
        const {
            assert!(BODY >= 15.);
        }
        let mut panel = Panel::for_test(Section::About, crate::theme::Theme::Light);
        for scale in [1., 1.25, 1.5, 2.] {
            panel.scale = scale;
            let [a, b] = LINKS.map(|(label, _, top)| bounds(&panel, label, top, BODY));
            assert!(a.y + a.h < b.y && b.y + b.h < panel.layout().height);
            assert!(b.x > panel.nav_w() && b.x + b.w < panel.content_w());
        }
    }
}
