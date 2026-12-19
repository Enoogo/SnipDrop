// SPDX-License-Identifier: GPL-3.0-only
//! 贴图右键菜单（PIN-4）：编辑、复制、保存、关闭、关闭全部。
//! 导出像素：去除阴影扩展、premultiplied → straight 还原（经 `pixmap_of`）。

use crate::app::popmenu;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::*;

use super::window::PinWindow;

const IDM_PIN_EDIT: usize = 41005;
const IDM_PIN_COPY: usize = 41001;
const IDM_PIN_SAVE: usize = 41002;
const IDM_PIN_CLOSE: usize = 41003;
const IDM_PIN_CLOSE_ALL: usize = 41004;

/// 显示右键菜单并分发动作（使用共享弹出菜单）。
pub(super) fn on_context_menu(win: &mut PinWindow) {
    use crate::i18n::OverlayKey as O;
    let hwnd = win.hwnd();
    let items = [
        (IDM_PIN_EDIT, O::PinMenuEdit, false),
        (IDM_PIN_COPY, O::PinMenuCopy, false),
        (IDM_PIN_SAVE, O::PinMenuSave, false),
        (IDM_PIN_CLOSE, O::PinMenuClose, true),
        (IDM_PIN_CLOSE_ALL, O::PinMenuCloseAll, false),
    ]
    .into_iter()
    .map(|(id, label, separator_before)| popmenu::Item {
        id,
        text: label.text(),
        separator_before,
    })
    .collect();
    let Some(selected) = popmenu::popup(hwnd, items, crate::theme::menu_theme()) else {
        return;
    };
    if !unsafe { IsWindow(Some(hwnd)) }.as_bool() {
        return;
    }
    match selected {
        // 进入标注编辑（ADR 0028，issue #56）：与贴图内按空格等价
        IDM_PIN_EDIT => super::request_edit(hwnd),
        IDM_PIN_COPY => {
            if let Some(pm) = win.export_content() {
                std::thread::spawn(move || {
                    if let Err(e) = crate::output::copy_to_clipboard(&pm) {
                        crate::app::message_box(
                            crate::app::main_window(),
                            &crate::i18n::fill(crate::i18n::OverlayKey::PinCopyFailed.text(), &[("e", &e.to_string())]),
                            MB_OK | MB_ICONERROR,
                        );
                    }
                });
            }
        }
        IDM_PIN_SAVE => {
            // 另存为（OUT-2）：交主窗口弹原生对话框（App 持有配置，可记住上次格式与目录）
            let _ = unsafe {
                let Ok(main) = FindWindowW(crate::app::WINDOW_CLASS, None) else {
                    return;
                };
                PostMessageW(
                    Some(main),
                    crate::app::WM_PIN_SAVE_REQUEST,
                    WPARAM(hwnd.0 as usize),
                    LPARAM(0),
                )
            };
        }
        IDM_PIN_CLOSE => {
            let _ = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        }
        IDM_PIN_CLOSE_ALL => super::close_all(),
        _ => {}
    }
}
