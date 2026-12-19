// SPDX-License-Identifier: GPL-3.0-only
//! SYS-6 · 成对定义浅色和深色的主色、容器和前景色。静态调色板可直接跨线程共享。
use super::{DARK, LIGHT, Palette, Theme, resolve};
use crate::settings::{Config, ThemeSetting};
use std::sync::{OnceLock, RwLock};

const TONES: [[u32; 5]; 8] = [
    [0x076a4f, 0xb5f4d3, 0x8ce8bb, 0x07513d, 0x003828],
    [0x345ca8, 0xd9e2ff, 0xafc6ff, 0x164587, 0x002e68],
    [0x00677e, 0xb4ebff, 0x83d2ed, 0x004e60, 0x003544],
    [0x6750a4, 0xeaddff, 0xd0bcff, 0x4f378b, 0x381e72],
    [0x44662a, 0xc4eda1, 0xa9d287, 0x2e4e14, 0x193700],
    [0x865300, 0xffddb0, 0xffb95c, 0x653e00, 0x482900],
    [0xa13d2b, 0xffdad2, 0xffb4a5, 0x812717, 0x601404],
    [0x954069, 0xffd8e7, 0xffafd1, 0x782850, 0x5b1039],
];
pub const DEFAULT_ACCENT: u8 = 1;
pub const COUNT: usize = TONES.len();
fn rgb(v: u32) -> [u8; 4] {
    [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]
}
fn blend(a: [u8; 4], b: [u8; 4], weight: u16) -> [u8; 4] {
    std::array::from_fn(|i| ((u16::from(a[i]) * (100 - weight) + u16::from(b[i]) * weight) / 100) as u8)
}
fn palette_pair([a, b, c, d, e]: [u32; 5]) -> [Palette; 2] {
    let light = Palette {
        accent: rgb(a),
        toggle_on: rgb(a),
        accent_soft: rgb(b),
        bg: blend(rgb(0xffffff), rgb(b), 12),
        container: blend(rgb(0xffffff), rgb(b), 43),
        toggle_off: blend(rgb(0xe5e5e5), rgb(b), 48),
        ..LIGHT
    };
    let dark = Palette {
        accent: rgb(c),
        toggle_on: rgb(c),
        accent_soft: rgb(d),
        on_accent: rgb(e),
        bg: blend(rgb(0x101014), rgb(d), 10),
        container: blend(rgb(0x1b1b20), rgb(d), 19),
        toggle_off: blend(rgb(0x49454f), rgb(d), 30),
        ..DARK
    };
    [light, dark]
}
pub fn colors(theme: Theme, index: u8) -> &'static Palette {
    static PALETTES: OnceLock<[[Palette; 2]; COUNT]> = OnceLock::new();
    if index == DEFAULT_ACCENT || index as usize >= COUNT {
        return super::palette(theme);
    }
    &PALETTES.get_or_init(|| TONES.map(palette_pair))[index as usize][usize::from(theme == Theme::Dark)]
}
pub fn configured(cfg: &Config) -> &'static Palette {
    colors(resolve(cfg.theme), cfg.accent)
}
static MENU: RwLock<(ThemeSetting, u8)> = RwLock::new((ThemeSetting::Follow, DEFAULT_ACCENT));
pub fn set_menu_theme(cfg: &Config) {
    *MENU.write().unwrap_or_else(|e| e.into_inner()) = (cfg.theme, cfg.accent);
}
pub fn menu_theme() -> &'static Palette {
    let (mode, index) = *MENU.read().unwrap_or_else(|e| e.into_inner());
    colors(resolve(mode), index)
}
