// SPDX-License-Identifier: GPL-3.0-only
//! SYS-5 设置窗口的消息分发和输入捕获。
use super::{controls, editkeys, reorder, savepage, theme_watch, window};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, PAINTSTRUCT};
use windows::Win32::UI::Input::KeyboardAndMouse::VK_SNAPSHOT;
use windows::Win32::UI::WindowsAndMessaging::*;

pub(super) unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_NCCREATE {
        return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
    }
    // 窗口销毁（DestroyWindow 同步发送）：必须 PostQuitMessage 结束面板消息循环，
    // 否则面板线程/主线程永久阻塞在 GetMessageW（见覆盖层同款修复，M3）。
    if msg == WM_DESTROY {
        unsafe {
            let _ = PostQuitMessage(0);
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
    }
    let Some(panel) = window::app_from(hwnd) else {
        return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
    };
    // 路径模板输入态（OUT-2 / ADR 0041）：字符 / 编辑键 / IME 消息全给输入框，
    // 命中即重绘并吞掉（不再进热键捕获或默认处理）
    if reorder::message(panel, msg, wparam.0, lparam.0) || editkeys::on_message(panel, msg, wparam.0, lparam.0) {
        window::repaint_full(hwnd, panel);
        return LRESULT(0);
    }
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            unsafe {
                let _ = BeginPaint(hwnd, &mut ps);
            }
            window::repaint_full(hwnd, panel);
            unsafe {
                let _ = EndPaint(hwnd, &ps);
            }
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as u16 as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
            let (nav_hover, hover) = panel.hover_at(x, y);
            // 下拉列表展开时行悬停无意义（改跟选项悬停，否则下层行会跟着亮）。
            // **比较也要用过滤后的值**：否则面板里存的是 `None`、每次比到 `Some(..)` 都算「变了」，
            // 鼠标在行上滑一次就全量重绘一次。
            let hover = if panel.open_select.is_some() { None } else { hover };
            let tab_hover = panel.hit_tab(x, y);
            let select_hover = if panel.open_select.is_some() {
                savepage::list_hover_at(panel, &panel.layout(), x, y)
            } else {
                None
            };
            if nav_hover != panel.nav_hover
                || hover != panel.hover
                || tab_hover != panel.tab_hover
                || select_hover != panel.select_hover
            {
                panel.nav_hover = nav_hover;
                panel.hover = hover;
                panel.tab_hover = tab_hover;
                panel.select_hover = select_hover;
                window::repaint_full(hwnd, panel);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as u16 as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
            panel.on_click(x, y);
            panel.fit_window(hwnd);
            window::repaint_full(hwnd, panel);
            LRESULT(0)
        }
        // PrintScreen（VK_SNAPSHOT）系统只派发松键消息、不派发按下消息，
        // 只监听 WM_KEYDOWN 会导致「点键帽后按 PrtScn 无反应」（#67）
        WM_SYSKEYUP | WM_KEYUP
            if matches!(wparam.0, 0x10..=0x12)
                && matches!(
                    panel.capturing,
                    Some(
                        controls::RowId::HotkeyCopyDrop
                            | controls::RowId::HotkeyRatio
                            | controls::RowId::HotkeyColorFormat
                            | controls::RowId::HotkeyColorCopy
                            | controls::RowId::HotkeyExit
                    )
                ) =>
        {
            if let Some(id) = panel.capturing
                && let Some(key) = controls::spec(id)
                && controls::conflict_for(&panel.config, id, wparam.0 as u32, 0).is_none()
            {
                key.apply(&mut panel.config, wparam.0 as u32, 0);
                panel.end_capture();
                panel.config_dirty = true;
            }
            window::repaint_full(hwnd, panel);
            LRESULT(0)
        }
        WM_SYSKEYUP | WM_KEYUP if (wparam.0 as u32) == VK_SNAPSHOT.0 as u32 && panel.capturing.is_some() => {
            panel.on_key(VK_SNAPSHOT.0 as u32);
            if panel.capturing.is_none() {
                window::repaint_full(hwnd, panel);
            }
            LRESULT(0)
        }
        // 鼠标键也能当热键（ADR 0019）：仅在捕获态接收，非捕获态交默认处理
        WM_MBUTTONDOWN | WM_XBUTTONDOWN if panel.capturing.is_some() => {
            if let Some(vk) = crate::app::mouse::message_vk(msg, wparam.0) {
                panel.on_key(vk);
                window::repaint_full(hwnd, panel);
            }
            LRESULT(1) // XBUTTON 已处理，TRUE 阻止继续分发
        }
        WM_SYSKEYDOWN | WM_KEYDOWN => {
            // 下拉列表展开时：Esc 收起（其余键不处理，交默认）
            if wparam.0 == 0x1B && (panel.help.take().is_some() || panel.var_help) {
                panel.var_help = false;
                window::repaint_full(hwnd, panel);
                return LRESULT(0);
            }
            if panel.open_select.is_some() && (wparam.0 as u32) == 0x1B {
                panel.open_select = None;
                panel.select_hover = None;
                window::repaint_full(hwnd, panel);
                return LRESULT(0);
            }
            // WM_SYSKEYDOWN：Alt 组合键走系统键路径，同样进入热键捕获（否则 Alt+A 捕获不到）
            if panel.capturing.is_some() {
                panel.on_key(wparam.0 as u32);
                // 捕获结束（键已记录 / Esc 取消）时刷新按钮显示：从等待态切回正常文案
                if panel.capturing.is_none() {
                    window::repaint_full(hwnd, panel);
                }
                // 捕获态吞掉按键，防止触发系统菜单或其它默认行为
                LRESULT(0)
            } else {
                // 非捕获态交给默认处理（Alt+F4 关闭、Tab 切换焦点等不能吞掉）
                unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
            }
        }
        // 系统深/浅色切换（SYS-6）：「跟随系统」时重解析调色板并重绘。
        // 管理员进程可能收不到用户级进程的广播（UIPI），故另有注册表监听保底。
        WM_SETTINGCHANGE => {
            if crate::theme::is_theme_change(lparam.0 as usize) && panel.refresh_system_theme() {
                window::repaint_full(hwnd, panel);
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        theme_watch::WM_THEME_CHANGED => {
            if panel.refresh_system_theme() {
                window::repaint_full(hwnd, panel);
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
