// SPDX-License-Identifier: GPL-3.0-only
//! 行点击的动作分发（SYS-2/7/8/9、CAP-5/6、OUT-2/3、EDT-16/18/19、ADR 0036/0037/0039/0041/0046）。

use windows::Win32::UI::WindowsAndMessaging::{MB_ICONWARNING, MB_OK};

use crate::app::message_box;
use crate::settings::{GroupState, ThemeSetting};

use super::Panel;
use crate::settings::panel::controls::RowId;

impl Panel {
    /// 点中一行之后按 ID 分发动作（导航 / 子页签 / 快捷键行 / 保存页已在上层处理）。
    pub(super) fn click_row(&mut self, id: RowId) {
        match id {
            // 连按两次退出（OUT-3，issue #120）：下次截图生效
            RowId::ConfirmCancel => {
                self.end_capture();
                self.config.confirm_cancel = !self.config.confirm_cancel;
                self.config_dirty = true;
            }
            RowId::Autostart => self.toggle_autostart(),
            RowId::ThemeFollow => {
                self.end_capture();
                self.set_theme(ThemeSetting::Follow);
            }
            RowId::ThemeLight => {
                self.end_capture();
                self.set_theme(ThemeSetting::Light);
            }
            RowId::ThemeDark => {
                self.end_capture();
                self.set_theme(ThemeSetting::Dark);
            }
            // 界面缩放（CAP-5）：改工作副本 + 立即按新倍率重排面板（ADR 0016），
            // 选完当场就能看到效果（调用方随后 fit_window + 重绘）
            RowId::DoubleClick => {
                self.end_capture();
                self.config.double_click_action = match self.config.double_click_action {
                    crate::settings::DoubleClickAction::Copy => crate::settings::DoubleClickAction::Pin,
                    crate::settings::DoubleClickAction::Pin => crate::settings::DoubleClickAction::Copy,
                };
                self.config_dirty = true;
            }
            // 窗口吸附（CAP-6 / ADR 0037，issue #62）：下次截图生效（与双击动作、贴图位置同一写回路径）
            RowId::WindowSnap => {
                self.end_capture();
                self.config.window_snap = !self.config.window_snap;
                self.config_dirty = true;
            }
            // 控件级捕捉（ADR 0039）：同样立即写回
            RowId::ControlSnap => {
                self.end_capture();
                self.config.control_snap = !self.config.control_snap;
                self.config_dirty = true;
            }
            // 首屏快捷键提示（ADR 0057 / issue #271）：纯视觉偏好，下次截图生效
            RowId::KeyHints => {
                self.end_capture();
                self.config.key_hints = !self.config.key_hints;
                self.config_dirty = true;
            }
            // 屏幕吸色（issue #281）：纯视觉偏好，下次截图生效
            RowId::ColorPicker => {
                self.end_capture();
                self.config.color_picker = !self.config.color_picker;
                self.config_dirty = true;
            }
            // 打开日志文件夹（SYS-9 / ADR 0046，issue #200）：日志常开，这里只负责
            // 把文件取出来。`log_dir` 保证目录存在，不必像「保存」页那样先判存在再提示。
            RowId::OpenLogFolder => {
                self.end_capture();
                crate::output::quick::open_folder(&crate::longshot::debug::log_dir());
            }
            RowId::DropEnabled => {
                self.config.drop.enabled = !self.config.drop.enabled;
                self.config_dirty = true;
            }
            RowId::DropWheel
            | RowId::DropMenu
            | RowId::DropArrange
            | RowId::DropMenuEdit
            | RowId::DropEnlarge
            | RowId::DropAnimate
            | RowId::DropEdit
            | RowId::DropKeep
            | RowId::DropShadow
            | RowId::DropRounded
            | RowId::DropOverlap => {
                let d = &mut self.config.drop;
                let field = match id {
                    RowId::DropWheel => &mut d.wheel_zoom,
                    RowId::DropMenu => &mut d.click_menu,
                    RowId::DropArrange => &mut d.menu_arrange,
                    RowId::DropMenuEdit => &mut d.menu_edit,
                    RowId::DropEnlarge => &mut d.enlarge,
                    RowId::DropAnimate => &mut d.animate_close,
                    RowId::DropEdit => &mut d.edit,
                    RowId::DropKeep => &mut d.keep_files,
                    RowId::DropShadow => &mut d.shadow,
                    RowId::DropOverlap => &mut d.allow_overlap,
                    _ => &mut d.rounded,
                };
                *field = !*field;
                self.config_dirty = true;
            }
            RowId::DropScale
            | RowId::DropMinEdge
            | RowId::DropEnlargeEdge
            | RowId::DropRadius
            | RowId::DropDwellRadius
            | RowId::DropDwellTime
            | RowId::DropRepulsion => {
                crate::settings::panel::textbox::begin(self, id);
            }
            RowId::Toolbar(slot) => {
                self.end_capture();
                let on = !self.config.toolbar.visible(slot);
                self.config.toolbar.set_visible(slot, on);
                self.config_dirty = true;
            }
            // 组头（EDT-16）：部分可见或全隐 → 全显；已全显 → 全隐
            RowId::ToolbarGroup(group) => {
                self.end_capture();
                let on = self.config.toolbar.group_state(group) != GroupState::All;
                self.config.toolbar.set_group_visible(group, on);
                self.config_dirty = true;
            }
            _ => self.end_capture(),
        }
    }

    /// 开机自启开关（SYS-4 / ADR 0048）：写回的是**回读到的真实状态**，两个方向都要报。
    fn toggle_autostart(&mut self) {
        self.end_capture();
        let next = !self.autostart_state.shows_enabled();
        // 返回的是回读到的**真实状态**，不是「schtasks 是否返回 0」：
        // 被安全软件立刻禁用 / 路径写错都会在这里暴露（issue #242）
        self.autostart_state = crate::app::autostart::set_autostart(next);
        // **两个方向都要报**，而且文案不同：只写「开失败要提示」的话，
        // 关不掉时开关还是亮着、却不给反馈，用户以为关掉了（审查 P1）。
        // 也不共用一条文案——「想开没开成」与「想关没关掉」说反了会误导。
        if self.autostart_state.shows_enabled() != next {
            let key = if next {
                crate::i18n::SettingsKey::AutostartNotApplied
            } else {
                crate::i18n::SettingsKey::AutostartStillEnabled
            };
            message_box(
                Some(self.hwnd),
                &crate::i18n::fill(key.text(), &[("reason", &self.autostart_state.describe())]),
                MB_OK | MB_ICONWARNING,
            );
            // 模态框关掉后系统不会自动重绘面板：开关的新样子得靠这一下
            // （否则它停在旧状态，直到别的动作触发重绘）
            unsafe {
                let _ = windows::Win32::Graphics::Gdi::InvalidateRect(Some(self.hwnd), None, false);
            }
        }
    }
}
