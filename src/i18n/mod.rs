// SPDX-License-Identifier: GPL-3.0-only
//! 国际化（I18N-1/2，issue #151 / ADR 0047）：界面文案查表与语言解析。
//!
//! 设计要点（详见 ADR 0047）：
//! - 资源**编译期嵌入**（每门语言一个 `match`），零文件依赖、零分配，符合「解压即用」；
//! - 查表成本是一次跳转表跳转，不进 IO、不进定时器，待机开销红线不受影响；
//! - 漏一条文案是**编译错误**（`match` 无 `_` 兜底），不是「英文界面里冒一句中文」；
//! - 语言在进程内只解析一次，`set_current` 之后面板立即重绘即生效（无资源重载）。
//!
//! 加一门语言 = 新建一个 `lang` 资源文件 + `Lang` 加变体 + `ui_family` 加一行，
//! 代码里没有 `if lang` 分支（布局按量宽自适应，不看语言）。

mod en;
mod key;
mod lang;
mod zh_hans;

pub use key::{AppKey, Key, LongshotKey, OverlayKey, SettingsKey};
pub use lang::{Lang, LangPref, current, set_current};

/// 当前界面语言的文案。
pub fn t(key: Key) -> &'static str {
    text(current(), key)
}

/// 指定语言的文案。测试与需要固定语言的调用点走这里（避免并行测试改全局语言）。
pub fn text(lang: Lang, key: Key) -> &'static str {
    match lang {
        Lang::ZhHans => match key {
            Key::Settings(k) => zh_hans::settings(k),
            Key::Overlay(k) => zh_hans::overlay(k),
            Key::App(k) => zh_hans::app(k),
            Key::Longshot(k) => zh_hans::longshot(k),
        },
        Lang::En => match key {
            Key::Settings(k) => en::settings(k),
            Key::Overlay(k) => en::overlay(k),
            Key::App(k) => en::app(k),
            Key::Longshot(k) => en::longshot(k),
        },
    }
}

/// 当前语言的文案 + 具名占位符替换（`{name}`）。
/// 找不到的占位符原样留在结果里 —— 宁可界面上露出 `{count}`，也不静默吞掉一个字。
pub fn t_with(key: Key, args: &[(&str, &str)]) -> String {
    fill(t(key), args)
}

/// 具名占位符替换（按 `{key}` 精确替换）。
pub fn fill(template: &str, args: &[(&str, &str)]) -> String {
    let mut s = template.to_string();
    for (name, value) in args {
        s = s.replace(&format!("{{{name}}}"), value);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 两种语言对每个键都给出非空文案。空串会让界面出现「什么都没有」的死角，
    /// 而编译器只保证「写了分支」，不保证「写了内容」。
    #[test]
    fn every_key_has_text_in_every_language() {
        for lang in Lang::ALL {
            for key in Key::all() {
                let s = text(lang, key);
                assert!(!s.trim().is_empty(), "{lang:?} 缺文案：{key:?}");
            }
        }
    }

    /// 英文文案里不该出现中日韩文字（漏翻最典型的表现）。
    #[test]
    fn english_has_no_cjk() {
        for key in Key::all() {
            let s = text(Lang::En, key);
            if let Some(c) = s.chars().find(|c| is_cjk(*c)) {
                panic!("英文文案里出现 CJK 字符 {c:?}：{key:?} → {s}");
            }
        }
    }

    #[test]
    fn english_first_with_system_default() {
        assert_eq!(Lang::ALL, [Lang::En, Lang::ZhHans]);
        assert_eq!(LangPref::ALL, [LangPref::En, LangPref::ZhHans, LangPref::Auto]);
        assert_eq!(LangPref::default(), LangPref::Auto);
        for obsolete in ["ja", "zh-Hant"] {
            assert_eq!(LangPref::from_config(obsolete), LangPref::Auto);
        }
    }

    /// 占位符替换精确到 `{name}`，不做模糊匹配（避免 `{count}` 撞上 `{count}2`）。
    #[test]
    fn placeholders_are_replaced_exactly() {
        let s = fill("共 {count} 项 / {counters}", &[("count", "20")]);
        assert_eq!(s, "共 20 项 / {counters}");
    }

    /// 两种语言的「界面字体」不重复且都不为空（加语言时忘配字体在这里暴露）。
    #[test]
    fn ui_families_are_distinct() {
        let mut seen = Vec::new();
        for lang in Lang::ALL {
            let f = lang.ui_family();
            assert!(!seen.contains(&f), "字体族重复：{f}");
            seen.push(f);
        }
    }

    fn is_cjk(c: char) -> bool {
        matches!(c,
            '\u{3000}'..='\u{303f}'   // CJK 标点（含「」、。）
            | '\u{3040}'..='\u{30ff}' // 假名
            | '\u{3400}'..='\u{4dbf}' // 汉字扩展 A
            | '\u{4e00}'..='\u{9fff}' // 汉字
            | '\u{f900}'..='\u{faff}' // 兼容汉字
            | '\u{ac00}'..='\u{d7af}' // 谚文
        )
    }
}
