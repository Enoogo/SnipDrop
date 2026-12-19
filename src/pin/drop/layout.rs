// SPDX-License-Identifier: GPL-3.0-only
//! 缩略图布局（OUT-5）。在统一坐标中排好行，再按选项转置、镜像。

use crate::settings::{Corner, DropConfig};
use windows::Win32::Foundation::RECT;

/// 两个阈值都比较原图的长边。放大只由独立开关触发。
pub(super) fn scaled(w: u32, h: u32, cfg: DropConfig) -> (u32, u32) {
    let edge = w.max(h);
    let target = if cfg.enlarge && edge < u32::from(cfg.enlarge_edge) {
        f64::from(cfg.enlarge_edge)
    } else {
        (f64::from(edge) * f64::from(cfg.percent) / 100.)
            .max(f64::from(cfg.min_edge))
            .min(f64::from(edge))
    };
    let scale = |v| ((f64::from(v) * target / f64::from(edge)).round() as u32).max(1);
    (scale(w), scale(h))
}

/// 整个工作区放不下时等比收紧，取走图片后恢复原比例，永不改写保存文件。
pub(super) fn arrange(work: RECT, sizes: &[(i32, i32)], cfg: DropConfig) -> Vec<RECT> {
    let (w, h) = ((work.right - work.left).max(1), (work.bottom - work.top).max(1));
    let axes = |x, y| if cfg.vertical_first { (y, x) } else { (x, y) };
    let (width, height) = axes(w, h);
    let sizes: Vec<_> = sizes.iter().map(|&(x, y)| axes(x, y)).collect();
    let right = matches!(cfg.corner, Corner::TopRight | Corner::BottomRight);
    let bottom = matches!(cfg.corner, Corner::BottomLeft | Corner::BottomRight);
    rows(width, height, &sizes, cfg.spacing())
        .into_iter()
        .map(|r| {
            let (x, y) = axes(r.left, r.top);
            let (dx, dy) = axes(r.right - r.left, r.bottom - r.top);
            let left = if right { work.right - x - dx } else { work.left + x };
            let top = if bottom { work.bottom - y - dy } else { work.top + y };
            RECT {
                left,
                top,
                right: left + dx,
                bottom: top + dy,
            }
        })
        .collect()
}

fn rows(width: i32, height: i32, sizes: &[(i32, i32)], mut gap: i32) -> Vec<RECT> {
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
                y += row + gap;
                x = 0;
                row = 0;
            }
            let left = x;
            let top = y;
            result.push(RECT {
                left,
                top,
                right: left + w,
                bottom: top + h,
            });
            x += w + gap;
            row = row.max(h);
        }
        if y + row <= height || scale < 0.00001 {
            return result;
        }
        // 空间不足先减小间距，避免超大间距把图片压缩成像素点。
        if gap > 0 {
            gap /= 2;
        } else {
            scale *= 0.90;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn proportional_thumbnails_keep_tiny_selections() {
        let mut cfg = DropConfig {
            percent: 20.,
            enlarge: false,
            ..Default::default()
        };
        assert_eq!(scaled(1920, 1080, cfg), (384, 216));
        assert_eq!(scaled(250, 500, cfg), (60, 120));
        assert_eq!(scaled(120, 24, cfg), (120, 24));
        assert_eq!(scaled(80, 40, cfg), (80, 40));
        cfg.enlarge = true;
        assert_eq!(scaled(40, 80, cfg), (80, 160));
        assert_eq!(scaled(160, 80, cfg), (120, 60));
        cfg.min_edge = 0;
        cfg.enlarge = false;
        cfg.percent = 25.;
        assert_eq!(scaled(21, 2, cfg), (5, 1));
        cfg.percent = 100.;
        assert_eq!(scaled(6, 12, cfg), (6, 12));
        cfg.enlarge = true;
        cfg.enlarge_edge = u16::MAX;
        assert_eq!(scaled(1, 1, cfg), (65535, 65535));
    }
    #[test]
    fn corners_and_direction_on_offset_monitor() {
        let work = RECT {
            left: -100,
            top: 15,
            right: 0,
            bottom: 115,
        };
        for corner in Corner::ALL {
            for vertical_first in [false, true] {
                let cfg = DropConfig {
                    corner,
                    vertical_first,
                    repulsion: 0,
                    ..Default::default()
                };
                let r = arrange(work, &[(40, 30), (35, 50), (48, 48)], cfg);
                let right = matches!(corner, Corner::TopRight | Corner::BottomRight);
                let bottom = matches!(corner, Corner::BottomLeft | Corner::BottomRight);
                let origin = |a: RECT| {
                    (
                        if right { -a.right } else { a.left + 100 },
                        if bottom { 115 - a.bottom } else { a.top - 15 },
                    )
                };
                assert_eq!(origin(r[0]), (0, 0));
                assert_eq!(origin(r[1]), if vertical_first { (0, 30) } else { (40, 0) });
                assert_eq!(origin(r[2]), if vertical_first { (40, 0) } else { (0, 50) });
            }
        }
    }
    #[test]
    fn rows_wrap_and_reflow() {
        let area = RECT {
            left: -100,
            top: 10,
            right: 0,
            bottom: 110,
        };
        let r = arrange(
            area,
            &[(60, 20), (40, 10), (25, 15)],
            DropConfig {
                repulsion: 0,
                ..Default::default()
            },
        );
        assert_eq!(r[1].left, -40);
        assert_eq!((r[2].left, r[2].top), (-100, 30));
        let r = arrange(area, &[(40, 10), (25, 15)], DropConfig::default());
        assert_eq!((r[1].left, r[1].top), (-52, 10));
        let r = arrange(area, &[(200, 100); 7], DropConfig::default());
        for (i, a) in r.iter().enumerate() {
            assert!(a.left >= area.left && a.top >= area.top && a.right <= area.right && a.bottom <= area.bottom);
            for b in &r[..i] {
                assert!(a.top >= b.bottom || a.left >= b.right);
            }
        }
    }
}
