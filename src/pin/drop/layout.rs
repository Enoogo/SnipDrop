// SPDX-License-Identifier: GPL-3.0-only
//! 缩略图布局（OUT-5）。同一行顶对齐，下一行从前一行最高缩略图下方开始。

use windows::Win32::Foundation::RECT;

pub(super) fn scaled(w: u32, h: u32, percent: f32) -> (u32, u32) {
    let scale = |v: u32| ((v as f64 * percent as f64 / 100.).round() as u32).clamp(1, v);
    (scale(w), scale(h))
}

/// 整个工作区放不下时等比收紧，取走图片后恢复原比例，永不改写保存文件。
pub(super) fn arrange(work: RECT, sizes: &[(i32, i32)]) -> Vec<RECT> {
    let width = (work.right - work.left).max(1);
    let height = (work.bottom - work.top).max(1);
    let mut result = Vec::with_capacity(sizes.len());
    let mut scale = 1.0_f64;
    for &(w, h) in sizes {
        scale = scale.min(width as f64 / w as f64).min(height as f64 / h as f64);
    }
    loop {
        result.clear();
        let (mut x, mut y, mut row) = (0, 0, 0);
        for &(w, h) in sizes {
            let w = ((w as f64 * scale).round() as i32).max(1);
            let h = ((h as f64 * scale).round() as i32).max(1);
            if x + w > width {
                y += row;
                x = 0;
                row = 0;
            }
            let left = work.left + x;
            let top = work.top + y;
            result.push(RECT {
                left,
                top,
                right: left + w,
                bottom: top + h,
            });
            x += w;
            row = row.max(h);
        }
        if y + row <= height || scale < 0.00001 {
            return result;
        }
        scale *= 0.90;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn proportional_thumbnails_keep_tiny_selections() {
        assert_eq!(scaled(1920, 1080, 20.), (384, 216));
        assert_eq!(scaled(21, 2, 25.), (5, 1));
        assert_eq!(scaled(6, 12, 100.), (6, 12));
    }
    #[test]
    fn rows_wrap_and_reflow() {
        let area = RECT {
            left: -100,
            top: 10,
            right: 0,
            bottom: 110,
        };
        let r = arrange(area, &[(60, 20), (40, 10), (25, 15)]);
        assert_eq!(r[1].left, -40);
        assert_eq!((r[2].left, r[2].top), (-100, 30));
        let r = arrange(area, &[(40, 10), (25, 15)]);
        assert_eq!((r[1].left, r[1].top), (-60, 10));
        let r = arrange(area, &[(200, 100); 7]);
        for (i, a) in r.iter().enumerate() {
            assert!(a.left >= area.left && a.top >= area.top && a.right <= area.right && a.bottom <= area.bottom);
            for b in &r[..i] {
                assert!(a.top >= b.bottom || a.left >= b.right);
            }
        }
    }
}
