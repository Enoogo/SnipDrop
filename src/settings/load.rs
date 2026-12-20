// SPDX-License-Identifier: GPL-3.0-only
//! 当前版本配置的读写（SYS-5）。

use std::path::PathBuf;

use super::Config;

impl Config {
    /// 配置目录：`%APPDATA%\snipdrop`。
    pub fn config_dir() -> PathBuf {
        let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
        PathBuf::from(appdata).join("snipdrop")
    }

    /// 配置文件路径。
    pub fn config_path() -> PathBuf {
        Self::config_dir().join("config-v2.toml")
    }

    /// 加载配置：文件缺失或解析失败时回退默认值（SYS-5）。
    pub fn load() -> Self {
        let text = std::fs::read_to_string(Self::config_path()).unwrap_or_default();
        Self::from_text(&text)
    }
    fn from_text(text: &str) -> Self {
        let mut cfg: Self = toml::from_str(text).unwrap_or_default();
        if let Ok(value) = toml::from_str::<toml::Value>(text)
            && value.get("menu").is_none()
            && let Some(d) = value.get("drop")
        {
            for (field, action) in [
                ("menu_arrange", super::MenuAction::Arrange),
                ("menu_edit", super::MenuAction::Edit),
            ] {
                if d.get(field).and_then(|b| b.as_bool()) == Some(false) {
                    cfg.menu.hidden.push(action)
                }
            }
        }
        cfg
    }

    /// 保存配置：自动创建目录，写入失败静默忽略。
    pub fn save(&self) {
        let text = toml::to_string_pretty(self).unwrap_or_default();
        let _ = std::fs::create_dir_all(Self::config_dir());
        let _ = std::fs::write(Self::config_path(), text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn previous_height_does_not_carry_forward() {
        let c = Config::from_text(
            "longshot_max_height = 30000\nkey_hints = true\n[drop]\nmenu_arrange = false\nslow_ms = 500",
        );
        assert_eq!(c.drop.slow_ms, 500);
        assert!(c.key_hints && c.pin_capturable && !c.drop.capturable && c.drop.animate_slide);
        assert!(!c.menu.visible(true).contains(&crate::settings::MenuAction::Arrange));
        assert!(!toml::to_string(&c).unwrap().contains("longshot_max_height"));
        assert_eq!(c.hotkey.toggle_drop_key, 0);
    }
}
