// SPDX-License-Identifier: GPL-3.0-only
//! 界面语言（I18N-1，issue #151 / ADR 0047）：配置偏好、系统语言解析、全局当前语言。
//!
//! 三条约定：
//! - **进程内只解析一次**，之后由 `set_lang` 更新全局值（面板内切换立即生效：查表是纯内存
//!   操作，没有「重载资源」这回事）。
//! - 语言名（English / 简体中文）用各语言自称，**不随界面语言翻译**。
//! - 未支持的系统语言一律回落 English —— 非中文系统首次启动就是英文界面，不用先去设置。

use std::sync::atomic::{AtomicU8, Ordering};

use serde::{Deserialize, Serialize};
use windows::Win32::Globalization::GetUserDefaultUILanguage;

/// 实际生效的界面语言。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Lang {
    /// 简体中文（源语言：文案逐字与引入 i18n 前一致）。
    #[default]
    ZhHans,
    /// English。
    En,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::En, Lang::ZhHans];

    /// 界面字体族。简体沿用历史默认（`Microsoft YaHei UI`），其余取系统自带的
    /// 该语言首选字体；缺字体时 DirectWrite 会走自己的 fallback 链，不会画出豆腐块。
    pub fn ui_family(self) -> &'static str {
        match self {
            Lang::ZhHans => "Microsoft YaHei UI",
            Lang::En => "Segoe UI",
        }
    }

    /// 全局存储用的稳定序号（不依赖 `repr`，改枚举顺序不影响已有值）。
    fn code(self) -> u8 {
        match self {
            Lang::ZhHans => 0,
            Lang::En => 1,
        }
    }

    fn decode(v: u8) -> Lang {
        match v {
            1 => Lang::En,
            _ => Lang::ZhHans,
        }
    }
}

/// 当前界面语言（全局）。初值简体中文：**测试与未初始化路径都保持历史行为**，
/// 只有 `set_lang` 才改变它。
static CURRENT: AtomicU8 = AtomicU8::new(0);

/// 当前界面语言。
pub fn current() -> Lang {
    Lang::decode(CURRENT.load(Ordering::Relaxed))
}

/// 设置当前界面语言（启动时一次；面板内切换时也用）。
pub fn set_current(lang: Lang) {
    CURRENT.store(lang.code(), Ordering::Relaxed);
}

/// 界面语言偏好。Auto 跟随系统。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LangPref {
    #[default]
    Auto,
    #[serde(rename = "zh-Hans")]
    ZhHans,
    En,
}

impl LangPref {
    /// English 排在首位，默认值仍为跟随系统。
    pub const ALL: [LangPref; 3] = [LangPref::En, LangPref::ZhHans, LangPref::Auto];

    /// 显式指定时对应的语言；`Auto` 返回 None。
    pub fn explicit(self) -> Option<Lang> {
        Some(match self {
            LangPref::Auto => return None,
            LangPref::ZhHans => Lang::ZhHans,
            LangPref::En => Lang::En,
        })
    }

    /// 解析偏好 → 实际语言（`Auto` 走系统首选 UI 语言）。
    pub fn resolve(self) -> Lang {
        self.explicit().unwrap_or_else(system_lang)
    }

    /// 语言自称（不随界面语言翻译）。
    pub fn native_name(self) -> &'static str {
        match self {
            LangPref::Auto => "",
            LangPref::ZhHans => "简体中文",
            LangPref::En => "English",
        }
    }
}

/// 系统首选 UI 语言 → 支持的语言。
fn system_lang() -> Lang {
    // `GetUserDefaultUILanguage` 无窗口依赖，可在消息循环之前调用。
    lang_of_langid(unsafe { GetUserDefaultUILanguage() })
}

/// Windows 中文系统使用简体中文，其余使用英语。
fn lang_of_langid(langid: u16) -> Lang {
    if langid & 0x03ff == 0x04 {
        Lang::ZhHans
    } else {
        Lang::En
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn langid_maps_to_lang() {
        assert_eq!(lang_of_langid(0x0804), Lang::ZhHans, "zh-CN");
        assert_eq!(lang_of_langid(0x1004), Lang::ZhHans, "zh-SG");
        assert_eq!(lang_of_langid(0x0409), Lang::En, "en-US");
        assert_eq!(lang_of_langid(0x0407), Lang::En, "德语回落 English");
        assert_eq!(lang_of_langid(0x0412), Lang::En, "韩语回落 English");
    }

    #[test]
    fn config_roundtrip_keeps_pref() {
        for language in LangPref::ALL {
            let cfg = crate::settings::Config {
                language,
                ..Default::default()
            };
            let back: crate::settings::Config = toml::from_str(&toml::to_string(&cfg).unwrap()).unwrap();
            assert_eq!(back.language, language);
        }
    }

    #[test]
    fn every_lang_has_its_own_ui_family() {
        let mut seen = Vec::new();
        for lang in Lang::ALL {
            let f = lang.ui_family();
            assert!(!f.is_empty());
            assert!(!seen.contains(&f), "字体族重复：{f}");
            seen.push(f);
        }
    }

    /// 全局存储的编解码往返（**不碰 `set_current`**：并行测试会读到被改动的全局语言，
    /// 让其它断言中文文案的用例偶发失败）。
    #[test]
    fn lang_code_roundtrips() {
        for lang in Lang::ALL {
            assert_eq!(Lang::decode(lang.code()), lang);
        }
        // 越界值不应 panic，一律回落简体（全局存储只可能被自己的 `code()` 写入）
        assert_eq!(Lang::decode(200), Lang::ZhHans);
    }
}
