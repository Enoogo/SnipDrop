// SPDX-License-Identifier: GPL-3.0-only
//! CAP-2 取色。按键由覆盖层统一分发，松开格式键才切换，复制后退出。

use super::super::Overlay;
use super::super::geometry::union_rect;
use super::draw;

impl Overlay {
    /// 鼠标移动（`WM_MOUSEMOVE`）后刷新取色浮层。
    ///
    /// 采样点 = 准心位置（画布坐标），永远读冻结帧原图（ADR 0055 §1）。
    /// 浮层旧矩形与新矩形的并集一起重绘，否则移动时光标旁会拖出一条残影。
    pub(in crate::overlay) fn on_picker_move(&mut self, x: i32, y: i32) {
        let old = self.picker.rect;
        if !self.refresh_picker(x, y) {
            return;
        }
        if let Some(r) = union_rect(old, self.picker.rect) {
            self.repaint(r);
        }
    }

    /// 切格式并重绘（`WM_KEYUP` 里 Shift 松开时调用）。
    pub(in crate::overlay) fn cycle_picker_format(&mut self) {
        let old = self.picker.rect;
        self.picker.cycle_format();
        let w = self.display.width() as i32;
        let h = self.display.height() as i32;
        // 矩形宽度按**最长格式串**量（见 `draw::measure`），所以通常不变；
        // 仍重算一次，避免将来改成按实际文本量宽时这里忘同步。
        self.picker.rect = draw::layout(&self.picker, w, h, self.ui);
        if let Some(r) = union_rect(old, self.picker.rect) {
            self.repaint(r);
        }
    }

    /// 复制当前色值到剪贴板并关闭覆盖层。没有采样结果（画布外）时什么也不做。
    pub(in crate::overlay) fn copy_picker_color(&mut self) {
        let Some(text) = self.picker.text() else {
            return;
        };
        match crate::output::copy_text_to_clipboard(&text) {
            Ok(()) => self.close(),
            // 写剪贴板失败不改任何状态：留在原画面让用户再按一次，比静默退出好
            Err(e) => crate::app::message_box(
                None,
                &crate::i18n::fill(crate::i18n::OverlayKey::OutputCopyFailed.text(), &[("e", &e)]),
                windows::Win32::UI::WindowsAndMessaging::MB_OK | windows::Win32::UI::WindowsAndMessaging::MB_ICONERROR,
            ),
        }
    }
}
