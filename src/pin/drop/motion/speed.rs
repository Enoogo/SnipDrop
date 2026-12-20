// SPDX-License-Identifier: GPL-3.0-only
//! OUT-5 连续低速判定。按实际经过时间计算，计时器、鼠标和 OLE 回调共用。
use std::time::{Duration, Instant};
use windows::Win32::Foundation::POINT;

#[derive(Clone, Copy)]
pub(super) struct SpeedGate {
    last: POINT,
    sampled: Instant,
    since: Instant,
    speed: u16,
    delay: Duration,
    timeout: Duration,
    armed_at: Option<Instant>,
}

impl SpeedGate {
    pub(super) fn new(last: POINT, now: Instant, speed: u16, ms: u16) -> Self {
        Self {
            last,
            sampled: now,
            since: now,
            speed,
            armed_at: None,
            timeout: Duration::ZERO,
            delay: Duration::from_millis(ms.into()),
        }
    }

    pub(super) fn timeout(mut self, ms: u32) -> Self {
        self.timeout = Duration::from_millis(ms.into());
        self
    }

    pub(super) fn restart(&mut self, pt: POINT, now: Instant) {
        self.last = pt;
        self.sampled = now;
        self.since = now;
    }

    pub(super) fn ready(&mut self, pt: POINT, now: Instant) -> bool {
        // 同一坐标的计时器消息只推进持续时间，不能把一次慢移拆成若干次静止和一次快移。
        // OLE 取消会重新进入本地拖动循环，restart 不能清除过期锁。
        if !self.timeout.is_zero() {
            if self.armed_at.is_none() && now.duration_since(self.since) >= self.delay {
                self.armed_at = Some(self.since + self.delay);
            }
            if self.armed_at.is_some_and(|t| now.duration_since(t) >= self.timeout) {
                return false;
            }
        }
        if pt != self.last {
            let dx = f64::from(pt.x) - f64::from(self.last.x);
            let dy = f64::from(pt.y) - f64::from(self.last.y);
            let elapsed = now.duration_since(self.sampled).as_secs_f64();
            self.last = pt;
            self.sampled = now;
            // 比较距离与速度乘时间，无需除法。同刻位移或零阈值下的任意位移都会重置。
            if dx.hypot(dy) > f64::from(self.speed) * elapsed {
                self.since = now;
                return false;
            }
        } else if self.speed > 0 {
            // 长时间停住后，不能把静止时间算进下一次快速移动。保留至少移动一个像素的采样时间。
            let horizon = Duration::from_secs_f64((1. / f64::from(self.speed)).max(0.05));
            if now.duration_since(self.sampled) > horizon {
                self.sampled = now - horizon;
            }
        }
        now.duration_since(self.since) >= self.delay
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timeout_latches_until_next_press() {
        let t = Instant::now();
        let p = POINT::default();
        let at = |n| t + Duration::from_millis(n);
        let mut gate = SpeedGate::new(p, t, 0, 300).timeout(1000);
        assert!(gate.ready(p, at(300)));
        gate.restart(p, at(600));
        assert!(!gate.ready(p, at(899)));
        assert!(gate.ready(p, at(1299)));
        assert!(!gate.ready(p, at(1300)));
        gate.restart(p, at(1310));
        assert!(!gate.ready(p, at(3000)));
        let mut next = SpeedGate::new(p, at(3000), 0, 300).timeout(0);
        assert!(!next.ready(p, at(3299)));
        assert!(next.ready(p, at(3300)));
        assert!(next.ready(p, at(999999)));
    }
    #[test]
    fn stationary_includes_boundary_and_resets_on_one_pixel() {
        let t = Instant::now();
        let at = |ms| t + Duration::from_millis(ms);
        let p = POINT { x: -600, y: 50 };
        let mut gate = SpeedGate::new(p, t, 0, 300);
        assert!(!gate.ready(p, at(299)));
        assert!(gate.ready(p, at(300)));
        let q = POINT { x: p.x + 1, ..p };
        assert!(!gate.ready(q, at(301)));
        assert!(!gate.ready(q, at(600)));
        assert!(gate.ready(q, at(601)));
    }

    #[test]
    fn slow_motion_between_timer_ticks_and_abrupt_release() {
        let t = Instant::now();
        let mut gate = SpeedGate::new(POINT::default(), t, 5, 300);
        for ms in (10..=500).step_by(10) {
            let pt = POINT {
                x: (ms / 200) as i32,
                y: 0,
            };
            assert_eq!(gate.ready(pt, t + Duration::from_millis(ms)), ms >= 300);
        }
        assert!(!gate.ready(POINT { x: 3, y: 0 }, t + Duration::from_millis(501)));
    }

    #[test]
    fn slow_travel_fast_reversal_and_recovery() {
        let t = Instant::now();
        let at = |ms| t + Duration::from_millis(ms);
        let p = |x| POINT { x, y: 0 };
        let mut gate = SpeedGate::new(p(0), t, 100, 300);
        for i in 1..=6 {
            assert_eq!(gate.ready(p(5 * i), at(50 * i as u64)), i == 6);
        }
        assert!(gate.ready(p(33), at(330)));
        assert!(!gate.ready(p(30), at(335)));
        assert!(!gate.ready(p(30), at(634)));
        assert!(gate.ready(p(30), at(635)));
        assert!(!gate.ready(p(50), at(735)));
    }
}
