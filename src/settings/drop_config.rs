// SPDX-License-Identifier: GPL-3.0-only
//! Drop 偏好（OUT-5）。无效比例只回退本项，不丢失其余偏好。

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DropConfig {
    pub enabled: bool,
    pub edit: bool,
    #[serde(deserialize_with = "deserialize_scale")]
    pub percent: f32,
}

impl Default for DropConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            edit: false,
            percent: 20.0,
        }
    }
}

impl DropConfig {
    pub fn instant(self) -> bool {
        self.enabled && !self.edit
    }

    pub fn parse(text: &str) -> Option<f32> {
        let text = text.trim();
        let value: f32 = text.strip_suffix(['%', '％']).unwrap_or(text).trim().parse().ok()?;
        (value > 0.0 && value <= 100.0).then_some(value)
    }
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
        assert!(!config.drop.instant() && !config.drop.edit);
        assert_eq!(config.drop.percent, 20.);
        config.drop.enabled = true;
        assert!(config.drop.instant());
        config.drop.edit = true;
        config.drop.percent = 37.5;
        assert!(!config.drop.instant());
        let text = toml::to_string(&config).unwrap();
        assert_eq!(Config::parse_with_migrations(&text).drop, config.drop);
        for bad in ["0", "-5", "101", "'bad'", "nan"] {
            let cfg = Config::parse_with_migrations(&format!("[drop]\nenabled = true\npercent = {bad}"));
            assert!(cfg.drop.enabled);
            assert_eq!(cfg.drop.percent, 20.);
        }
        assert_eq!(DropConfig::parse(" 25 % "), Some(25.));
        assert_eq!(DropConfig::parse("100％"), Some(100.));
        assert_eq!(DropConfig::parse("12.5"), Some(12.5));
    }
}
