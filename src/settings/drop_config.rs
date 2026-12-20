// SPDX-License-Identifier: GPL-3.0-only
//! Drop 偏好（OUT-5）。无效比例只回退本项，不丢失其余偏好。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Corner {
    #[default]
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Corner {
    pub const ALL: [Self; 4] = [Self::TopLeft, Self::TopRight, Self::BottomLeft, Self::BottomRight];
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DropConfig {
    pub enabled: bool,
    pub wheel_zoom: bool,
    pub capturable: bool,
    pub animate_slide: bool,
    pub timeout_ms: u32,
    pub edit: bool,
    #[serde(deserialize_with = "deserialize_scale")]
    pub percent: f32,
    pub min_edge: u16,
    pub enlarge: bool,
    #[serde(deserialize_with = "positive")]
    pub enlarge_edge: u16,
    pub animate_close: bool,
    pub keep_files: bool,
    pub shadow: bool,
    pub rounded: bool,
    pub radius: u16,
    pub allow_overlap: bool,
    pub repulsion: u16,
    pub corner: Corner,
    pub vertical_first: bool,
    /// 0 要求鼠标完全静止。
    pub speed_px_s: u16,
    #[serde(deserialize_with = "positive")]
    pub slow_ms: u16,
}

impl Default for DropConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            wheel_zoom: true,
            capturable: false,
            animate_slide: true,
            timeout_ms: 1000,
            edit: false,
            percent: 30.0,
            min_edge: 120,
            enlarge: true,
            enlarge_edge: 160,
            animate_close: true,
            keep_files: false,
            shadow: true,
            rounded: true,
            radius: 8,
            allow_overlap: false,
            repulsion: 8,
            corner: Corner::TopLeft,
            vertical_first: false,
            speed_px_s: 0,
            slow_ms: 300,
        }
    }
}

impl DropConfig {
    pub(crate) fn spacing(self) -> i32 {
        if self.allow_overlap { 0 } else { self.repulsion.into() }
    }

    pub fn instant(self) -> bool {
        self.enabled && !self.edit
    }

    pub fn parse(text: &str) -> Option<f32> {
        let text = text.trim();
        let value: f32 = text.strip_suffix(['%', '％']).unwrap_or(text).trim().parse().ok()?;
        (value > 0.0 && value <= 100.0).then_some(value)
    }
}

fn positive<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u16, D::Error> {
    Ok(u16::deserialize(d)?.max(1))
}

fn deserialize_scale<'de, D: serde::Deserializer<'de>>(d: D) -> Result<f32, D::Error> {
    let raw = toml::Value::deserialize(d)?;
    let input = raw.as_str().map(str::to_owned).unwrap_or_else(|| raw.to_string());
    Ok(DropConfig::parse(&input).unwrap_or_else(|| DropConfig::default().percent))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Config;

    #[test]
    fn drop_modes_and_scale_roundtrip() {
        let mut config = Config::default();
        assert!(config.drop.instant() && !config.drop.edit);
        assert_eq!(config.drop.percent, 30.);
        assert!(!config.drop.keep_files && config.drop.shadow && config.drop.rounded);
        assert_eq!((config.drop.speed_px_s, config.drop.slow_ms), (0, 300));
        assert!(config.drop.animate_close && config.drop.enlarge);
        assert_eq!((config.drop.min_edge, config.drop.enlarge_edge), (120, 160));
        let legacy: Config =
            toml::from_str("[drop]\nenabled = false\nenlarge = false\ndwell_radius = 9\ndwell_ms = 765").unwrap();
        assert_eq!((legacy.drop.speed_px_s, legacy.drop.slow_ms), (0, 300));
        assert!(!legacy.drop.enabled && !legacy.drop.enlarge);
        assert!(legacy.drop.wheel_zoom && !legacy.drop.capturable && legacy.drop.animate_slide);
        assert_eq!(legacy.drop.timeout_ms, 1000);
        assert_eq!(legacy.hotkey.copy_drop_key, super::super::UNBOUND);
        config.drop.timeout_ms = 0;
        config.drop.min_edge = 210;
        config.drop.enlarge = true;
        config.drop.enlarge_edge = 300;
        config.drop.animate_close = false;
        config.drop.enabled = true;
        config.drop.keep_files = true;
        assert!(!config.drop.allow_overlap);
        assert_eq!(config.drop.repulsion, 8);
        config.drop.allow_overlap = true;
        config.drop.repulsion = 14;
        config.drop.shadow = false;
        config.drop.rounded = false;
        config.drop.radius = 15;
        config.drop.corner = Corner::BottomRight;
        config.drop.vertical_first = true;
        config.drop.slow_ms = 800;
        config.drop.speed_px_s = 6;
        assert!(config.drop.instant());
        config.drop.edit = true;
        config.drop.percent = 37.5;
        assert!(!config.drop.instant());
        let text = toml::to_string(&config).unwrap();
        assert_eq!(toml::from_str::<Config>(&text).unwrap().drop, config.drop);
        for bad in ["0", "-5", "101", "'bad'", "nan"] {
            let cfg = toml::from_str::<Config>(&format!("[drop]\nenabled = true\npercent = {bad}")).unwrap();
            assert!(cfg.drop.enabled);
            assert_eq!(cfg.drop.percent, 30.);
        }
        assert_eq!(DropConfig::parse(" 25 % "), Some(25.));
        assert_eq!(DropConfig::parse("100％"), Some(100.));
        assert_eq!(DropConfig::parse("12.5"), Some(12.5));
    }
}
