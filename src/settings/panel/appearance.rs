// SPDX-License-Identifier: GPL-3.0-only
//! SYS-6 · 主题色绘制与命中共用坐标。
use super::{Panel, controls::Section, draw::draw_text};
use crate::{
    i18n::SettingsKey as K,
    overlay::{geometry::SelRect, shape::rounded_rect},
    render::icon::{self, Icon},
    theme,
};
use tiny_skia::Pixmap;

fn center(i: usize, s: f32) -> (f32, f32) {
    ((250. + i as f32 * 80.) * s, 245. * s)
}
pub(super) fn choose(panel: &mut Panel, x: i32, y: i32) -> bool {
    if panel.section != Section::Appearance {
        return false;
    }
    if panel.config.pin_border && panel.layout().items.iter().any(|item|{
        matches!(item,super::controls::Item::Row(r) if r.id==super::controls::RowId::PinColor && crate::overlay::geometry::in_rect(swatch(r,panel.scale),x,y))
    }){
        use windows::Win32::{Foundation::COLORREF,UI::Controls::Dialogs::{ChooseColorW,CHOOSECOLORW,CC_RGBINIT,CC_FULLOPEN}};
        let mut custom=[COLORREF(0xffffff);16];
        let [r,g,b]=panel.config.pin_color;
        let mut options=CHOOSECOLORW{
            lStructSize:size_of::<CHOOSECOLORW>() as u32,
            hwndOwner:panel.hwnd,
            rgbResult:COLORREF(u32::from_le_bytes([r,g,b,0])),
            lpCustColors:custom.as_mut_ptr(),
            Flags:CC_RGBINIT|CC_FULLOPEN,
            ..Default::default()
        };
        if unsafe{ChooseColorW(&mut options)}.as_bool(){
            let [r,g,b,_]=options.rgbResult.0.to_le_bytes();
            panel.config.pin_color=[r,g,b];
            panel.config_dirty=true;
        }
        return true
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
    draw_text(pm, 208. * s, 179. * s, K::AccentLabel.text(), 16. * s, p.text);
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
        let sample = tone.accent;
        for (r, c) in [(29., p.accent), (26., p.bg), (22., sample)] {
            if selected || r == 22. {
                rounded_rect(pm, rect(cx / s - r, cy / s - r, r * 2., r * 2.), r * s, c, None);
            }
        }
        if selected {
            icon::draw(pm, Icon::Check, cx, cy, 27. * s, tone.on_accent);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn colors_apply_and_persist() {
        let mut p = Panel::for_test(Section::Appearance, theme::Theme::Light);
        p.config.theme = crate::settings::ThemeSetting::Light;
        assert_eq!(p.config.accent, 1);
        assert_eq!(toml::from_str::<crate::settings::Config>("").unwrap().accent, 1);
        assert!(p.palette.accent[2] > p.palette.accent[1]);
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

pub(super) fn swatch(row: &super::controls::Row, s: f32) -> SelRect {
    let d = (26. * s) as i32;
    SelRect {
        x: row.control.x - d - (12. * s) as i32,
        y: row.rect.y + (row.rect.h - d) / 2,
        w: d,
        h: d,
    }
}

pub(super) fn commit_field(panel: &mut Panel, id: super::controls::RowId, text: &str) -> bool {
    use super::controls::RowId;
    if id == RowId::PinWidth {
        if let Ok(n) = text.trim().parse::<u8>()
            && (1..=32).contains(&n)
        {
            panel.config.pin_width = n;
            panel.config_dirty = true;
        }
        return true;
    }
    if id == RowId::PinColor {
        let hex = text.trim().trim_start_matches('#');
        if hex.len() == 6
            && let Ok(value) = u32::from_str_radix(hex, 16)
        {
            let [_, r, g, b] = value.to_be_bytes();
            panel.config.pin_color = [r, g, b];
            panel.config_dirty = true;
        }
        return true;
    }

    false
}
