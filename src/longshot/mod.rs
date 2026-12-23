// SPDX-License-Identifier: GPL-3.0-only
//! 长截图（LNG-1/3/4/5/6/7/10/11）：框选滚动视口 → 用户手动滚动 → 条带拼接 → 输出。
//!
//! 模块分工：`stitch` 条带匹配纯函数、`rows` 行缓冲画布、`engine` 拼接状态机、
//! `session` 会话状态机、`window` 执行窗口、`bar` 状态条绘制、`present` 上屏、
//! `preview` 拼接结果预览窗。

pub const PNG_MAX: u32 = i32::MAX as u32;
mod auto;
mod bar;
mod border;
// 日志目录给设置面板的「打开日志文件夹」用（SYS-9 / ADR 0046），故对外可见
pub(crate) mod debug;
mod engine;
mod events;
mod export;
mod present;
mod preview;
mod rows;
mod session;
mod stitch;
mod tip;
mod window;

use windows::Win32::Foundation::HINSTANCE;
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK};

/// 调试日志用的相对时间戳（毫秒，从本模块首调用起算）。
pub(crate) fn window_start_ms() -> u128 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis()
}

/// 后台线程里的错误框挂到主窗口上：不挂 owner 的 `MessageBoxW` 是一个无主窗口，
/// 既不置前也关不掉（长截图窗口已关，屏上干看着一个不知道从哪冒出来的框）。
fn main_owner() -> Option<windows::Win32::Foundation::HWND> {
    crate::app::main_window()
}

/// 长截图主流程：创建执行窗口阻塞运行，完成后复制到剪贴板并保存。
/// 保存目标：用户点过「另存为」则写到所选路径；否则自动存到默认目录（PNG）。
/// 文件保存完成后再尝试复制，超出剪贴板容量时给出文件位置。
pub fn run(
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    hinstance: HINSTANCE,
    max_height: u32,
    palette: &'static crate::theme::Palette,
    ui_scale: crate::settings::UiScale,
    save: crate::settings::SavePrefs,
) {
    let Some(outcome) = window::run(x, y, w, h, hinstance, max_height, palette, ui_scale, save) else {
        return; // 取消或失败（窗口内已提示）
    };
    let window::Outcome { canvas, save_as } = outcome;
    std::thread::spawn(move || {
        let path = match save_as {
            Some(path) => path,
            None => {
                let dir = crate::output::default_save_dir();
                let _ = std::fs::create_dir_all(&dir);
                dir.join(crate::output::timestamped_filename("png"))
            }
        };
        if let Err(e) = export::save(&canvas, &path) {
            let text = crate::i18n::fill(
                crate::i18n::OverlayKey::OutputSaveFailed.text(),
                &[("e", &e.to_string())],
            );
            crate::app::message_box(main_owner(), &text, MB_OK | MB_ICONERROR);
        }
    });
}
