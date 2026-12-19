// SPDX-License-Identifier: GPL-3.0-only
//! OUT-5：只对进入间距的矩形做整数平移。没有动画或物理模拟，也不重新处理像素。
use super::{CONFIG, Thumbnail, WINDOWS};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos};

fn near(a: RECT, b: RECT, gap: i32) -> bool {
    a.left < b.right + gap && b.left < a.right + gap && a.top < b.bottom + gap && b.top < a.bottom + gap
}

fn at(r: RECT, x: i32, y: i32) -> RECT {
    RECT {
        left: x,
        top: y,
        right: x + (r.right - r.left),
        bottom: y + (r.bottom - r.top),
    }
}

/// 优先向最近的边移动，遇到屏幕边缘或其他图片则换一个方向。
fn beside(r: RECT, b: RECT, area: RECT, gap: i32, free: impl Fn(RECT) -> bool) -> Option<RECT> {
    let candidates = [
        at(r, b.right + gap, r.top),
        at(r, b.left - gap - (r.right - r.left), r.top),
        at(r, r.left, b.bottom + gap),
        at(r, r.left, b.top - gap - (r.bottom - r.top)),
    ];
    candidates
        .into_iter()
        .filter(|c| {
            c.left >= area.left && c.right <= area.right && c.top >= area.top && c.bottom <= area.bottom && free(*c)
        })
        .min_by_key(|c| c.left.abs_diff(r.left) + c.top.abs_diff(r.top))
}

fn work(r: RECT) -> RECT {
    crate::app::work_area_at((r.left + r.right) / 2, (r.top + r.bottom) / 2)
}

/// 指针真的移动时才检查。未碰撞时只扫一遍列表，不分配、不调用窗口 API。
pub(super) fn push(hwnd: HWND, dx: i32, dy: i32) {
    let cfg = CONFIG.get();
    if cfg.allow_overlap {
        return;
    }
    let gap = cfg.spacing();
    let mut jobs = Vec::new();
    WINDOWS.with_borrow_mut(|list| {
        let Some((_, p)) = list.iter().find(|(id, _)| *id == hwnd) else {
            return;
        };
        let a = p.placed;
        let active = at(a, a.left + dx, a.top + dy);
        for i in 0..list.len() {
            let (id, p) = &list[i];
            if *id == hwnd || p.closing.is_some() || !near(active, p.placed, gap) {
                continue;
            }
            let free = |c| {
                list.iter()
                    .all(|(other, t)| other == id || *other == hwnd || !near(c, t.placed, gap))
            };
            let Some(to) = beside(p.placed, active, work(p.placed), gap, free) else {
                continue;
            };
            let (id, p) = &mut list[i];
            p.placed = to;
            p.pushed = true;
            if let Some(frame) = p.frame {
                jobs.push((*id, frame.origin(to)));
            }
        }
    });
    for (id, pos) in jobs {
        unsafe {
            let _ = SetWindowPos(id, None, pos.x, pos.y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }
}

/// 新图、松手或设置变化时执行。固定刚放下的图，再安排已手动定位的图，最后安排自动图。
pub(super) fn settle(list: &[(HWND, Thumbnail)], rects: &mut [RECT], priority: Option<HWND>, gap: i32) -> bool {
    let mut used = Vec::with_capacity(list.len());
    if let Some(i) = list.iter().position(|(id, _)| Some(*id) == priority) {
        used.push(rects[i]);
    }
    for manual in [true, false] {
        for ((id, p), r) in list.iter().zip(rects.iter_mut()) {
            if Some(*id) == priority || p.manual.is_some() != manual {
                continue;
            }
            if let Some(&b) = used.iter().find(|&&b| near(*r, b, gap)) {
                let area = work(*r);
                let free = |c| used.iter().all(|&u| !near(c, u, gap));
                // 四周已满时沿邻图边缘找空位。只在落点被占用时需要此步骤。
                let slot = beside(*r, b, area, gap, free)
                    .or_else(|| used.iter().find_map(|&u| beside(*r, u, area, gap, free)));
                let Some(next) = slot else { return false };
                *r = next;
            }
            used.push(*r);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_gap_is_stable_and_zero_allows_touching() {
        let a = RECT {
            left: -80,
            top: 10,
            right: -20,
            bottom: 40,
        };
        assert!(!near(a, at(a, -12, 10), 8));
        assert!(near(a, at(a, -13, 10), 8));
        assert!(!near(a, at(a, -20, 10), 0));
        assert!(near(a, at(a, -21, 10), 0));
    }
    #[test]
    fn minimal_push_avoids_edges_and_neighbors() {
        let area = RECT {
            left: 0,
            top: 0,
            right: 300,
            bottom: 200,
        };
        let b = RECT {
            left: 0,
            top: 0,
            right: 70,
            bottom: 50,
        };
        let r = at(b, 65, 0);
        assert_eq!(beside(r, b, area, 8, |_| true), Some(at(r, 78, 0)));
        assert_eq!(beside(r, b, area, 8, |c| c.top != 0), Some(at(r, 65, 58)));
    }
}
