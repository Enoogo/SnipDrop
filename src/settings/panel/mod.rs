// SPDX-License-Identifier: GPL-3.0-only
//! 设置面板（M3）：自绘设置窗口（tiny-skia 绘制 + DirectWrite 文字）。
//! 布局为左侧分类导航 + 右侧内容区；主线程模态运行，交互只改工作副本 `config`，
//! 关闭时经 `App::apply_panel_config` 统一写回、保存并重注册热键；
//! 主题与开机自启即时生效（面板自身重绘 + 任务计划写入）。
//! 窗口尺寸固定为横向矩形（宽 > 高），切换分类页不改变窗口大小。

mod about;
mod appearance;
mod controls;
mod draw;
mod drop_page;
mod editkeys;
mod info;
mod interact;
mod keycap;
mod link;
mod messages;
use messages::wndproc;
// 离屏渲染测试（ADR 0041）：只在测试构建里编译
#[cfg(test)]
mod render_tests;
mod reorder;
mod savepage;
mod textbox;
mod theme_watch;
mod toolbar_page;
mod widgets;
mod window;

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{DeleteDC, DeleteObject, HBITMAP, HDC, InvalidateRect, UpdateWindow};
use windows::Win32::UI::Input::Ime::HIMC;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use crate::app::{App, message_box};
use crate::theme::{self, Palette};

use controls::{RowId, Section};

const WINDOW_CLASS: PCWSTR = w!("snipdrop.settings");

/// 面板运行时状态。
pub struct Panel {
    reorder: reorder::State,
    pub palette: &'static Palette,
    /// 工作副本（关闭时写回）。
    pub config: crate::settings::Config,
    /// 界面缩放系数（与截图覆盖层同一套，ADR 0016）：改设置时立即重算并重排窗口，
    /// 面板自身当场就能反映新倍率。
    pub scale: f32,
    /// 内容区悬停行下标。
    pub hover: Option<usize>,
    /// 导航栏悬停分类。
    pub nav_hover: Option<Section>,
    /// 当前分类页。
    pub section: Section,
    /// 正在捕获的热键。
    pub capturing: Option<RowId>,
    /// 面板窗口句柄（IME 关联操作用）。
    pub(super) hwnd: HWND,
    /// 捕获期间的 IME 上下文（禁输入法，防止按键被 IME 改写为 0xE5 之类的键码）。
    pub(super) ime_old: HIMC,
    /// 开机自启真实状态（SYS-4 / issue #242）：每次打开面板与切换开关后重新查询，
    /// 不缓存、不依赖配置。开关显示值由 `shows_enabled()` 现算，
    /// **不另存一份 bool**（两份状态迟早不同步）。
    pub autostart_state: crate::app::autostart::AutostartState,
    /// 配置有改动、待立即应用（热键/主题即时生效，不等面板关闭）。
    pub(super) config_dirty: bool,
    /// 路径模板的输入态（OUT-2 / ADR 0041）：`Some` 时面板吃掉字符与方向键。
    pub(super) editing: Option<textbox::Editing>,
    /// 「变量说明」浮层是否展开（OUT-2 / ADR 0041）。
    pub(super) var_help: bool,
    help: Option<crate::i18n::SettingsKey>,
    /// 快捷键页当前的子页签（ADR 0041）：纯视图状态，不落配置。
    pub(super) hotkey_group: controls::KeyGroup,
    /// 子页签悬停项（与行悬停分开：页签不是行）。
    pub(super) tab_hover: Option<controls::KeyGroup>,
    /// 展开中的下拉列表（OUT-2 / ADR 0041）：`格式` / `如果文件存在`。
    /// 有值时点击**只**用于选选项或关闭，绝不穿透到其它控件。
    pub(super) open_select: Option<controls::RowId>,
    /// 下拉列表的悬停项下标。
    pub(super) select_hover: Option<usize>,
    /// 预览用的时间样本（OUT-2 / ADR 0041）：**只在打开面板时采样一次**，不随重绘重算——
    /// 鼠标一动就重绘，若每次都取新时间，`$ss$` / `$ts$` 会让预览文字乱跳。
    /// 代价：改完模板后 `$ts$` 的预览仍是打开面板那一刻的值（真实保存时才取当前时间）；
    /// 预览的用途是「看模板拼出来长什么样」，不需要逐秒精确。
    pub(super) preview_time: crate::output::quick::TimeParts,
    /// 上屏缓冲（DIB section）。
    pub(super) dib_bmp: HBITMAP,
    pub(super) mem_dc: HDC,
    pub(super) dib_bits: *mut u8,
}

impl Panel {
    /// 当前页的布局（带快捷键页当前子页签）：绘制、命中、高度全走这一份，
    /// 避免「画的是 A 组、点的是 B 组」这种错位。
    pub(super) fn layout(&self) -> controls::Layout {
        if self.section == Section::Menu {
            let mut items = Section::ALL.into_iter().map(controls::Item::Nav).collect();
            controls::toolbar_layout::menu_rows(self.scale, &self.config.menu, &mut items);
            return controls::Layout {
                items,
                height: (controls::H as f32 * self.scale) as i32,
                tab_bar: None,
            };
        }
        if self.section == Section::Toolbar {
            return controls::toolbar_layout::layout(self.scale, &self.config.toolbar, self.reorder.offset);
        }
        controls::layout_with(self.section, self.scale, self.hotkey_group)
    }

    /// 测试用：不依赖窗口的 `Panel`（离屏渲染与控件逻辑的用例共用）。
    #[cfg(test)]
    pub(super) fn for_test(section: Section, theme: theme::Theme) -> Panel {
        Panel {
            palette: theme::palette(theme),
            config: crate::settings::Config::default(),
            scale: 1.0,
            hover: None,
            reorder: Default::default(),
            nav_hover: None,
            section,
            capturing: None,
            hwnd: HWND::default(),
            ime_old: HIMC(std::ptr::null_mut()),
            autostart_state: crate::app::autostart::AutostartState::NotSet,
            config_dirty: false,
            editing: None,
            var_help: false,
            help: None,
            hotkey_group: controls::KeyGroup::Capture,
            tab_hover: None,
            open_select: None,
            select_hover: None,
            preview_time: crate::output::quick::TimeParts::now(),
            dib_bmp: Default::default(),
            mem_dc: Default::default(),
            dib_bits: std::ptr::null_mut(),
        }
    }
}

impl Drop for Panel {
    fn drop(&mut self) {
        unsafe {
            if !self.dib_bmp.0.is_null() {
                let _ = DeleteObject(self.dib_bmp.into());
            }
            if !self.mem_dc.0.is_null() {
                let _ = DeleteDC(self.mem_dc);
            }
        }
    }
}

/// 打开设置面板（主线程模态，阻塞到窗口关闭）。
pub fn run(app: &mut App) {
    let hinstance = app.hinstance;
    // 自启开关显示任务计划的**真实状态**，而非配置猜测（SYS-4 / issue #242）：
    // 被禁用或路径失效在打开面板时就看得出来。只查一次（一次 COM 往返，几毫秒）。
    let autostart_state = crate::app::autostart::query();
    let mut panel = Panel {
        palette: crate::theme::configured(&app.config),
        config: app.config.clone(),
        scale: 1.0,
        hover: None,
        reorder: Default::default(),
        nav_hover: None,
        section: Section::General,
        capturing: None,
        hwnd: HWND::default(),
        ime_old: HIMC(std::ptr::null_mut()),
        autostart_state,
        config_dirty: false,
        editing: None,
        var_help: false,
        help: None,
        hotkey_group: controls::KeyGroup::Capture,
        tab_hover: None,
        open_select: None,
        select_hover: None,
        preview_time: crate::output::quick::TimeParts::now(),
        dib_bmp: Default::default(),
        mem_dc: Default::default(),
        dib_bits: std::ptr::null_mut(),
    };

    let hwnd = match window::create_window(hinstance, &mut panel) {
        Ok(h) => h,
        Err(e) => {
            message_box(None, &e, MB_OK | MB_ICONERROR);
            return;
        }
    };
    panel.hwnd = hwnd;
    // 系统深/浅色切换时刷新面板配色（SYS-6）：注册表通知线程，drop 即停
    let _theme_watch = theme_watch::ThemeWatch::spawn(hwnd);
    // 标题栏由 DWM 绘制：创建后先按当前主题着色（切换主题时在 `set_theme` 里更新）
    window::apply_dark_titlebar(hwnd, theme::resolve(panel.config.theme) == theme::Theme::Dark);
    let raw = Box::into_raw(Box::new(panel));
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw as isize);
        let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);
        let _ = InvalidateRect(Some(hwnd), None, false);
        let _ = UpdateWindow(hwnd);
    }

    // 面板消息循环：WM_DESTROY 时 wndproc 调 PostQuitMessage(0) 结束。
    // 每轮检查 config_dirty：热键/主题改动立即写回应用（不等关闭），
    // 避免面板开着时旧热键仍生效、新热键无反应的困惑。
    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 != 0 {
            let _ = TranslateMessage(&msg);
            let _ = DispatchMessageW(&msg);
            let p = &mut *raw;
            if p.config_dirty {
                p.config_dirty = false;
                let cfg = p.config.clone();
                app.apply_panel_config(&cfg);
            } else if p.config.drop.enabled != app.config.drop.enabled || p.config.pin_border != app.config.pin_border {
                p.config.drop.enabled = app.config.drop.enabled;
                p.config.pin_border = app.config.pin_border;
                window::repaint_full(hwnd, p);
            }
        }
    }

    let panel = unsafe { Box::from_raw(raw) };
    // 兜底：恢复输入法 + 最后同步一次配置（如改完直接关窗）
    let mut panel = panel;
    panel.restore_ime();
    // 关面板时正在编辑路径模板（OUT-2 / ADR 0041）：先把输入内容写回工作副本，
    // 否则用户敲完直接按 Alt+F4 关窗会丢掉刚改的模板
    textbox::commit(&mut panel);
    app.apply_panel_config(&panel.config);
    unsafe {
        let _ = DestroyWindow(hwnd);
    }
}

/// 把已打开的面板窗口还原并置前（托盘再点一次 / 右键菜单「设置」）。
///
/// 面板是主线程上的模态泵（`run` 阻塞到窗口关闭），已打开时再调 `run` 会多开一个窗口，
/// 所以只能激活现有的那个。调用方与面板同线程（主窗口过程里调），这里直接操作窗口即可。
pub fn focus_existing() {
    unsafe {
        let Ok(hwnd) = FindWindowW(WINDOW_CLASS, None) else {
            return;
        };
        // 最小化时要先还原，否则 SetForegroundWindow 只改任务栏状态、窗口还是收着的
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);
    }
}
