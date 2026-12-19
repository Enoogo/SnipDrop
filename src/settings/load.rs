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
        toml::from_str(&text).unwrap_or_default()
    }

    /// 保存配置：自动创建目录，写入失败静默忽略。
    pub fn save(&self) {
        let text = toml::to_string_pretty(self).unwrap_or_default();
        let _ = std::fs::create_dir_all(Self::config_dir());
        let _ = std::fs::write(Self::config_path(), text);
    }
}
