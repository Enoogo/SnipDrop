// SPDX-License-Identifier: GPL-3.0-only
//! CAP-2 框选约束及截图内的指针降速。状态随覆盖层销毁，从不改写系统鼠标速度。
use super::{Overlay, geometry::SelRect, interaction::Phase};
use windows::Win32::UI::{
    Input::KeyboardAndMouse::GetKeyState,
    WindowsAndMessaging::{GetForegroundWindow, SetCursorPos},
};

#[derive(Default)]
pub(super) struct Precision {
    pub wheel_speed: bool,
    level: i32,
    wheel: i32,
    last: Option<(i32, i32)>,
    carry: (i32, i32),
    pub ratio: Option<(i32, i32)>,
    pub tap: bool,
    held: bool,
}
impl Precision {
    pub fn new(wheel_speed: bool) -> Self {
        Self {
            wheel_speed,
            ..Default::default()
        }
    }
    fn scroll(&mut self, x: i32, y: i32, delta: i16) {
        self.wheel += i32::from(delta);
        self.level = (self.level + self.wheel / 120).clamp(0, 4);
        self.wheel %= 120;
        self.last = Some((x, y));
        self.carry = (0, 0);
    }
    fn project(&mut self, x: i32, y: i32) -> (i32, i32) {
        let (a, b) = self.last.unwrap_or((x, y));
        let divisor = 1 << self.level;
        let dx = x - a + self.carry.0;
        let dy = y - b + self.carry.1;
        self.carry = (dx % divisor, dy % divisor);
        let pos = (a + dx / divisor, b + dy / divisor);
        self.last = Some(pos);
        pos
    }
}
impl Overlay {
    pub(super) fn precision_scroll(&mut self, x: i32, y: i32, delta: i16) -> bool {
        if !self.precision.wheel_speed
            || self.locked_selection
            || self.selection.is_some() && self.phase != Phase::Selecting
        {
            return false;
        }
        self.precision.scroll(x, y, delta);
        true
    }
    pub(super) fn precision_move(&mut self, x: i32, y: i32) -> (i32, i32) {
        let p = &mut self.precision;
        if p.level == 0
            || self.locked_selection
            || (self.selection.is_some() && self.phase != Phase::Selecting)
            || unsafe { GetForegroundWindow() } != self.hwnd
        {
            p.last = None;
            return (x, y);
        }
        let next = p.project(x, y);
        if next != (x, y)
            && unsafe { SetCursorPos(self.capture.origin_x + next.0, self.capture.origin_y + next.1) }.is_err()
        {
            p.last = None;
            return (x, y);
        }
        next
    }
    pub(super) fn begin_ratio(&mut self) {
        let key = self.local_keys.ratio_key;
        self.precision.ratio =
            (key != 0 && (self.precision.held || unsafe { GetKeyState(key as i32) } < 0)).then_some((1, 1));
        self.precision.tap = false;
    }
    pub(super) fn local_down(&mut self, vk: u32) -> bool {
        if vk == 0 {
            return false;
        }
        if vk != self.local_keys.color_format_key {
            self.precision.tap = false;
        }
        if vk == self.local_keys.exit_key {
            self.on_cancel(vk);
            return true;
        }
        if vk == self.local_keys.ratio_key {
            self.precision.held = true;
        }
        if vk == self.local_keys.ratio_key && self.phase == Phase::Selecting && self.drag.is_some() {
            let ratio = self
                .selection
                .filter(|r| r.w > 1 && r.h > 1)
                .map(|r| (r.w, r.h))
                .unwrap_or((1, 1));
            self.precision.ratio.get_or_insert(ratio);
            self.precision.tap = false;
            return true;
        }
        if self.picker_shown() {
            if vk == self.local_keys.color_copy_key {
                self.copy_picker_color();
                return true;
            }
            if vk == self.local_keys.color_format_key {
                self.precision.tap = true;
                return true;
            }
        }
        false
    }
    pub(super) fn local_up_after_focus_loss(&mut self) {
        self.precision.held = false;
        self.precision.ratio = None;
        self.precision.tap = false;
        self.precision.last = None;
    }
    pub(super) fn local_up(&mut self, vk: u32) {
        if vk == 0 {
            return;
        }
        if vk == self.local_keys.ratio_key {
            self.precision.held = false;
            self.precision.ratio = None;
        }
        if vk == self.local_keys.color_format_key && std::mem::take(&mut self.precision.tap) && self.picker_shown() {
            self.cycle_picker_format();
        }
    }
}

pub(super) fn constrained(orig: SelRect, x: i32, y: i32, max_x: i32, max_y: i32, ratio: Option<(i32, i32)>) -> SelRect {
    let Some((w, h)) = ratio else {
        return SelRect::normalized(orig.x, orig.y, x, y);
    };
    let dx = x - orig.x;
    let dy = y - orig.y;
    let (w, h) = (w as f64, h as f64);
    let avail_x = if dx < 0 { orig.x } else { max_x - orig.x };
    let avail_y = if dy < 0 { orig.y } else { max_y - orig.y };
    let k = (dx.abs() as f64 / w)
        .max(dy.abs() as f64 / h)
        .min(avail_x as f64 / w)
        .min(avail_y as f64 / h)
        .max(0.);
    let ww = (w * k).round() as i32;
    let hh = (h * k).round() as i32;
    SelRect::normalized(
        orig.x,
        orig.y,
        orig.x + if dx < 0 { -ww } else { ww },
        orig.y + if dy < 0 { -hh } else { hh },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn square_and_ratio_hold_in_reverse_and_at_edges() {
        let orig = SelRect {
            x: 100,
            y: 90,
            w: 1,
            h: 1,
        };
        let rect = |x, y, r| constrained(orig, x, y, 200, 200, r);
        let square = rect(50, 65, Some((1, 1)));
        assert_eq!((square.x, square.y, square.w, square.h), (50, 40, 50, 50));
        let half = rect(150, 115, None);
        assert_eq!(rect(150, 115, Some((half.w, half.h))), half);
        let limited = rect(160, 195, Some((50, 25)));
        assert_eq!((limited.w, limited.h), (100, 50));
        assert_eq!(rect(160, 195, None).h, 105);
    }
    #[test]
    fn pointer_keeps_fractional_motion_and_never_accelerates() {
        let mut p = Precision::new(true);
        p.scroll(0, 0, 120);
        assert_eq!(p.project(1, -1), (0, 0));
        assert_eq!(p.project(0, 0), (0, 0));
        assert_eq!(p.project(1, -1), (1, -1));
        p.scroll(1, -1, -600);
        assert_eq!(p.project(12, 0), (12, 0));
    }
}
