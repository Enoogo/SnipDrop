// SPDX-License-Identifier: GPL-3.0-only
//! OUT-5 缩略图菜单始终留在点击处的显示器上。
use windows::Win32::Foundation::{POINT, RECT};

pub(super) fn beside(pt: POINT, w: i32, h: i32, work: RECT, image: RECT, gap: i32) -> (i32, i32) {
    let right = (work.right - w).max(work.left);
    let bottom = (work.bottom - h).max(work.top);
    // 四边沿鼠标对齐，四角在空间紧张时可进一步减少遮挡。
    let xs = [image.right + gap, image.left - w - gap, pt.x - w / 2];
    let ys = [image.bottom + gap, image.top - h - gap, pt.y - h / 2];
    let mut best = (i64::MAX, i64::MAX);
    let mut origin = (work.left, work.top);
    for (i, x) in xs.into_iter().enumerate() {
        for (j, y) in ys.into_iter().enumerate() {
            if i == 2 && j == 2 {
                continue;
            }
            let x = x.clamp(work.left, right);
            let y = y.clamp(work.top, bottom);
            let overlap_w = ((x + w).min(image.right) - x.max(image.left)).max(0);
            let overlap_h = ((y + h).min(image.bottom) - y.max(image.top)).max(0);
            let dx = i64::from(x + w / 2 - pt.x);
            let dy = i64::from(y + h / 2 - pt.y);
            let score = (i64::from(overlap_w) * i64::from(overlap_h), dx * dx + dy * dy);
            if score < best {
                best = score;
                origin = (x, y);
            }
        }
    }
    origin
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn avoids_thumbnails_on_edges_and_secondary_displays() {
        let work = RECT {
            left: -1200,
            top: -200,
            right: 0,
            bottom: 600,
        };
        for left in [-1200, -750, -190] {
            for top in [-200, 40, 440] {
                let image = RECT {
                    left,
                    top,
                    right: left + 190,
                    bottom: top + 160,
                };
                let (x, y) = beside(
                    POINT {
                        x: left + 45,
                        y: top + 70,
                    },
                    230,
                    112,
                    work,
                    image,
                    8,
                );
                assert!(x >= work.left && y >= work.top && x + 230 <= 0 && y + 112 <= 600);
                assert!(x + 230 <= left || x >= image.right || y + 112 <= top || y >= image.bottom);
            }
        }
    }
    #[test]
    fn picks_smallest_intersection_if_every_side_is_tight() {
        let work = RECT {
            left: 0,
            top: 0,
            right: 500,
            bottom: 400,
        };
        let image = RECT {
            left: 40,
            top: 30,
            right: 410,
            bottom: 390,
        };
        assert_eq!(beside(POINT { x: 50, y: 350 }, 200, 100, work, image, 8), (300, 0));
    }
}
