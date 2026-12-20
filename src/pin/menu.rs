// SPDX-License-Identifier: GPL-3.0-only
//! PIN-3 / OUT-5 两种窗口进入同一套右键菜单，嵌套消息循环结束后重新校验句柄。
use crate::app::popmenu;
use crate::settings::{MenuAction as A, MenuConfig};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::*;

thread_local! {pub(super) static MENU:std::cell::RefCell<MenuConfig>=Default::default();}

pub(super) fn on_context_menu(hwnd: HWND) {
    let mut rect = RECT::default();
    if unsafe { GetWindowRect(hwnd, &mut rect) }.is_ok() {
        show(hwnd, rect, false);
    }
}
pub(super) fn show(hwnd: HWND, rect: RECT, thumb: bool) {
    let order = MENU.with_borrow(|cfg| cfg.visible(thumb));
    if order.is_empty() {
        return;
    }
    let items = order
        .iter()
        .enumerate()
        .map(|(i, a)| popmenu::Item {
            id: a.command(),
            text: a.label(),
            separator_before: i > 0
                && matches!(a, A::Close | A::CloseAll)
                && !matches!(order[i - 1], A::Close | A::CloseAll),
        })
        .collect();
    let Some(id) = popmenu::popup_avoiding(hwnd, items, crate::theme::menu_theme(), Some(rect)) else {
        return;
    };
    if !(if thumb {
        super::drop::edit::contains(hwnd)
    } else {
        super::pins().contains(&(hwnd.0 as usize))
    }) {
        return;
    }
    let Some(action) = order.iter().find(|a| a.command() == id) else {
        return;
    };
    match action {
        A::Edit => super::request_edit(hwnd),
        A::Copy => {
            if let Some(pm) = super::export_content(hwnd) {
                std::thread::spawn(move || {
                    if let Err(e) = crate::output::copy_to_clipboard(&pm) {
                        crate::app::message_box(
                            crate::app::main_window(),
                            &crate::i18n::fill(crate::i18n::OverlayKey::PinCopyFailed.text(), &[("e", &e)]),
                            MB_OK | MB_ICONERROR,
                        );
                    }
                });
            }
        }
        A::Save => unsafe {
            if let Ok(main) = FindWindowW(crate::app::WINDOW_CLASS, None) {
                let _ = PostMessageW(
                    Some(main),
                    crate::app::WM_PIN_SAVE_REQUEST,
                    WPARAM(hwnd.0 as usize),
                    LPARAM(0),
                );
            }
        },
        A::Arrange => super::drop::actions::arrange(),
        A::Reset => {
            let handles = super::pins().clone();
            for h in handles {
                if let Some(w) = unsafe { super::dib::pin_from(HWND(h as *mut _)) } {
                    w.reset();
                }
            }
        }
        A::Close if thumb => super::drop::close::request(hwnd),
        A::Close => unsafe {
            let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
        },
        A::CloseAll if thumb => super::drop::clear(),
        A::CloseAll => super::close_all(),
    }
}
