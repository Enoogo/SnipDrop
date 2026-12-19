// SPDX-License-Identifier: GPL-3.0-only
//! SYS-6 · 外观预览与主题色命中共用坐标。
use super::{Panel, controls::Section, draw::draw_text};
use crate::{
    i18n::SettingsKey as K,
    overlay::{geometry::SelRect, shape::rounded_rect},
    render::icon::{self, Icon},
    theme,
};
use tiny_skia::Pixmap;

fn center(i: usize, s: f32) -> (f32, f32) {
    ((250. + i as f32 * 80.) * s, 345. * s)
}
pub(super) fn choose(panel: &mut Panel, x: i32, y: i32) -> bool {
    if panel.section != Section::Appearance {
        return false;
    }
    for i in 0..theme::COUNT {
        let (cx, cy) = center(i, panel.scale);
        if (x as f32 - cx).hypot(y as f32 - cy) <= 29. * panel.scale {
            panel.config.accent = i as u8;
            panel.palette = theme::configured(&panel.config);
            panel.config_dirty = true;
            return true;
        }
    }
    false
}

pub(super) fn draw(pm: &mut Pixmap, panel: &Panel) {
    if panel.section != Section::Appearance {
        return;
    }
    let (s, p) = (panel.scale, panel.palette);
    let mode = if p.bg[0] > 128 {
        theme::Theme::Light
    } else {
        theme::Theme::Dark
    };
    draw_text(pm, 208. * s, 275. * s, K::AccentLabel.text(), 16. * s, p.text);
    let rect = |x: f32, y: f32, w: f32, h: f32| SelRect {
        x: (x * s) as i32,
        y: (y * s) as i32,
        w: (w * s) as i32,
        h: (h * s) as i32,
    };
    for i in 0..theme::COUNT {
        let tone = theme::colors(mode, i as u8);
        let (cx, cy) = center(i, s);
        let selected = p.accent == tone.accent;
        let sample = if i == 0 { tone.toggle_on } else { tone.accent };
        for (r, c) in [(29., p.accent), (26., p.bg), (22., sample)] {
            if selected || r == 22. {
                rounded_rect(pm, rect(cx / s - r, cy / s - r, r * 2., r * 2.), r * s, c, None);
            }
        }
        if selected {
            icon::draw(
                pm,
                Icon::Check,
                cx,
                cy,
                27. * s,
                if i == 0 { [0, 75, 53, 255] } else { tone.on_accent },
            );
        }
    }
    rounded_rect(pm, rect(208., 404., 642., 138.), 24. * s, p.container, None);
    draw_text(pm, 230. * s, 422. * s, K::AccentPreview.text(), 15. * s, p.text_dim);
    rounded_rect(pm, rect(230., 460., 596., 60.), 30. * s, p.bg, None);
    for (i, ic) in [
        Icon::Move,
        Icon::Rect,
        Icon::Arrow,
        Icon::Text,
        Icon::Blur,
        Icon::Freehand,
        Icon::Undo,
        Icon::Pin,
        Icon::Copy,
        Icon::Save,
    ]
    .into_iter()
    .enumerate()
    {
        let x = 264. + i as f32 * 58.5;
        if i == 2 || i == 9 {
            rounded_rect(
                pm,
                rect(x - 23., 467., 46., 46.),
                23. * s,
                if i == 2 { p.accent_soft } else { p.accent },
                None,
            );
        }
        icon::draw(
            pm,
            ic,
            x * s,
            490. * s,
            28. * s,
            match i {
                2 => p.accent,
                9 => p.on_accent,
                _ => p.icon,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn colors_apply_and_persist() {
        let mut p = Panel::for_test(Section::Appearance, theme::Theme::Light);
        p.config.theme = crate::settings::ThemeSetting::Light;
        assert!(p.palette.toggle_on[1] > p.palette.toggle_on[0]);
        for i in 0..theme::COUNT {
            let (x, y) = center(i, 1.);
            p.on_click(x as i32, y as i32);
            assert_eq!(p.config.accent, i as u8);
            assert_eq!(p.palette.accent, theme::colors(theme::Theme::Light, i as u8).accent);
            let s = toml::to_string(&p.config).unwrap();
            assert_eq!(toml::from_str::<crate::settings::Config>(&s).unwrap().accent, i as u8);
        }
    }
}
