// SPDX-License-Identifier: GPL-3.0-only
//! M4 自动滚动。以低频滚轮输入驱动目标窗口，拼接仍由现有帧定位和文档坐标去重负责。
//!
//! 自动模式不会根据“到底”猜测结束。用户可以随时再次点同一方向按钮暂停，
//! 或用 Enter / Esc 收尾。目标窗口切换、存储失败和持续定位失败会安全停止注入。

use std::time::{Duration, Instant};

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_WHEEL, MOUSEINPUT, SendInput,
};
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

use super::session::{Hint, Session};

/// 自动滚动方向。正值是页面向下滚动，负值是页面向上滚动。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Direction {
    Up,
    Down,
}

impl Direction {
    fn wheel_delta(self) -> i32 {
        match self {
            Self::Up => -120,
            Self::Down => 120,
        }
    }
}

/// 自动滚动运行状态。
pub(super) struct AutoState {
    pub(super) direction: Option<Direction>,
    target: HWND,
    last_wheel: Instant,
    failure_ticks: u8,
}

const WHEEL_INTERVAL: Duration = Duration::from_millis(250);
const MAX_FAILURE_TICKS: u8 = 8;

impl AutoState {
    pub(super) fn new() -> Self {
        Self {
            direction: None,
            target: HWND::default(),
            last_wheel: Instant::now(),
            failure_ticks: 0,
        }
    }

    pub(super) fn active(&self) -> bool {
        self.direction.is_some()
    }

    pub(super) fn toggle(&mut self, direction: Direction) {
        if self.direction == Some(direction) {
            self.stop();
        } else {
            self.direction = Some(direction);
            self.target = unsafe { GetForegroundWindow() };
            self.last_wheel = Instant::now() - WHEEL_INTERVAL;
            self.failure_ticks = 0;
        }
    }

    pub(super) fn stop(&mut self) {
        self.direction = None;
        self.target = HWND::default();
        self.failure_ticks = 0;
    }

    /// 注入一格滚轮。返回 false 表示目标窗口已切换或输入注入失败。
    pub(super) fn inject_if_due(&mut self) -> bool {
        let Some(direction) = self.direction else { return true };
        if unsafe { GetForegroundWindow() } != self.target {
            self.stop();
            return false;
        }
        if self.last_wheel.elapsed() < WHEEL_INTERVAL {
            return true;
        }
        let input = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    mouseData: direction.wheel_delta() as u32,
                    dwFlags: MOUSEEVENTF_WHEEL,
                    ..Default::default()
                },
            },
        };
        let sent = unsafe { SendInput(&[input], std::mem::size_of::<INPUT>() as i32) };
        if sent != 1 {
            self.stop();
            return false;
        }
        self.last_wheel = Instant::now();
        true
    }

    /// 允许短暂的平滑滚动 / 页面动画失败，持续失败才停止自动模式。
    pub(super) fn accept_session_hint(&mut self, session: &Session) -> bool {
        match session.hint() {
            Hint::Failed | Hint::Transparent => {
                self.failure_ticks = self.failure_ticks.saturating_add(1);
                self.failure_ticks < MAX_FAILURE_TICKS
            }
            Hint::StorageError | Hint::Cancelled | Hint::Finished => false,
            Hint::None => {
                self.failure_ticks = 0;
                true
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direction_has_expected_wheel_sign() {
        assert!(Direction::Down.wheel_delta() > 0);
        assert!(Direction::Up.wheel_delta() < 0);
        assert_eq!(Direction::Down.wheel_delta().abs(), Direction::Up.wheel_delta().abs());
    }

    #[test]
    fn toggling_same_direction_stops_and_other_direction_restarts() {
        let mut state = AutoState::new();
        state.toggle(Direction::Down);
        assert_eq!(state.direction, Some(Direction::Down));
        state.toggle(Direction::Down);
        assert!(!state.active());
        state.toggle(Direction::Up);
        assert_eq!(state.direction, Some(Direction::Up));
    }
}
