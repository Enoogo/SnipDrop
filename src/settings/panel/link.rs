// SPDX-License-Identifier: GPL-3.0-only
//! 设置页操作按钮（SYS-2 / OUT-2）。

use tiny_skia::{Pixmap, Transform};

use crate::editor::Point;
use crate::i18n::SettingsKey as K;
use crate::overlay::geometry::SelRect;
use crate::overlay::shape::rounded_rect;
use crate::render::text as dwrite;

use super::Panel;
use super::controls::RowId;

pub(super) fn fixed_button_text(id: RowId) -> Option<&'static str> {
    match id {
        RowId::ResetKeys => Some(K::KeyResetAll.text()),
        RowId::SaveOpenFolder => Some(K::SaveOpenFolder.text()),
        RowId::OpenLogFolder => Some(K::GeneralOpenLogFolderBtn.text()),
        RowId::VarHelp => Some(K::SaveVarHelp.text()),
        _ => None,
    }
}

/// 按钮几何（纯计算，便于测试）：高度与快捷键行的键帽一致（30px 基准），宽度按文字量算，
/// 右对齐、不超出控件区。
fn btn_geom(control: SelRect, text_w: f32, s: f32) -> SelRect {
    let pad = 16.0 * s;
    let bh = (30.0 * s) as i32;
    let bw = ((text_w + pad * 2.0) as i32).clamp((90.0 * s) as i32, control.w);
    SelRect {
        x: control.x + control.w - bw,
        y: control.y + (control.h - bh) / 2,
        w: bw,
        h: bh,
    }
}

/// 按钮行的按钮矩形：绘制与鼠标命中共用这一份几何，保证「看得见的边界 == 点得中的边界」。
/// 命中测试必须用它——曾经整行可点，按钮外一点就触发（比按钮自身宽得多）。
pub(super) fn button_rect(panel: &Panel, row: &super::controls::Row) -> SelRect {
    if row.id == RowId::VarHelp {
        let d = (28. * panel.scale) as i32;
        return SelRect {
            x: row.control.x + row.control.w - d,
            y: row.rect.y + (row.rect.h - d) / 2,
            w: d,
            h: d,
        };
    }
    button_geom(panel, row).0
}

/// 按钮矩形 + 文案宽度（绘制需要宽度来居中文字，不重复测量）。
fn button_geom(panel: &Panel, row: &super::controls::Row) -> (SelRect, f32) {
    let s = panel.scale;
    let text = fixed_button_text(row.id).unwrap_or_default();
    let (tw, _) = dwrite::measure(text, &dwrite::FontSpec::new(15.0 * s));
    (btn_geom(row.control, tw, s), tw)
}

fn paint_button(pixmap: &mut Pixmap, panel: &Panel, btn: SelRect, text: &str, hovered: bool) {
    let p = panel.palette;
    let s = panel.scale;
    let (fill, border, fg) = if hovered {
        (p.accent_soft, p.accent, p.accent)
    } else {
        ([p.bg[0], p.bg[1], p.bg[2], 255], p.border, p.text)
    };
    rounded_rect(pixmap, btn, (6.0 * s) as f32, fill, Some(border));
    let size = 15.0 * s;
    let (tw, _) = dwrite::measure(text, &dwrite::FontSpec::new(size));
    let x = btn.x as f32 + (btn.w as f32 - tw) / 2.0;
    let y = btn.y as f32 + (btn.h as f32 - size * 1.2) / 2.0;
    dwrite::draw(
        pixmap,
        Point::new(x, y),
        text,
        &dwrite::FontSpec::new(size),
        fg,
        Transform::identity(),
    );
}

/// 按钮风格行：真正的按钮外观（圆角底 + 边框 + 居中文字）。
/// `hovered`：鼠标悬停在按钮上时给强调底色，明确「可点」（悬停在行内空白处不算）。
pub(super) fn draw_button(pixmap: &mut Pixmap, panel: &Panel, row: &super::controls::Row, hovered: bool) {
    let text = fixed_button_text(row.id).unwrap_or_default();
    if row.id == RowId::VarHelp {
        crate::info::icon(pixmap, button_rect(panel, row), panel.palette.accent);
    } else {
        paint_button(pixmap, panel, button_rect(panel, row), text, hovered);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::panel::controls::{Item, Section, layout};

    /// 固定文案的按钮不能被更新状态盖掉（回归：快捷键页「恢复默认」曾显示成「已是最新」）。
    #[test]
    fn fixed_buttons_keep_their_text() {
        let mut seen = Vec::new();
        for sec in Section::ALL {
            for item in layout(sec, 1.0).items {
                let Item::Row(r) = item else { continue };
                if r.kind != super::super::controls::RowKind::Button {
                    continue;
                }
                let text = fixed_button_text(r.id).unwrap();
                match r.id {
                    RowId::ResetKeys => assert_eq!(text, "全部恢复默认", "快捷键页按钮文案错位"),
                    RowId::SaveOpenFolder => assert_eq!(text, "打开文件夹"),
                    RowId::OpenLogFolder => assert_eq!(text, "打开日志文件夹"),
                    RowId::VarHelp => assert_eq!(text, "变量说明"),
                    _ => assert!(!text.is_empty(), "{:?} 按钮文案为空", r.id),
                }
                seen.push(r.id);
            }
        }
        assert!(seen.contains(&RowId::ResetKeys), "快捷键页应有「全部恢复默认」按钮");
        assert!(seen.contains(&RowId::SaveOpenFolder), "保存页应有「打开文件夹」按钮");
        assert!(seen.contains(&RowId::OpenLogFolder), "通用页应有「打开日志文件夹」按钮");
    }

    /// 按钮矩形不占满行（否则会出现「按钮外一点就触发」）：右对齐、比行矮、比控件区窄。
    #[test]
    fn button_rect_stays_inside_control() {
        // 标准行的控件区：260 宽 × 46 高，起点在行右侧
        let c = SelRect {
            x: 400,
            y: 0,
            w: 260,
            h: 46,
        };
        let r = btn_geom(c, 60.0, 1.0);
        assert_eq!(r.x + r.w, c.x + c.w, "按钮应与控件区右对齐");
        assert!(r.x > c.x, "按钮左缘不应贴到控件区左缘：{r:?}");
        assert!(r.h < c.h, "按钮应比行矮：{r:?}");
        // 文案极长时钳到控件区宽度（仍不越出控件区、更不占满整行）
        let wide = btn_geom(c, 999.0, 1.0);
        assert_eq!(wide.w, c.w);
        assert_eq!(wide.x + wide.w, c.x + c.w);
        // 高 DPI 下同样成立（控件区几何也跟着缩放）
        let hi_c = SelRect {
            x: 800,
            y: 0,
            w: 520,
            h: 92,
        };
        let hi = btn_geom(hi_c, 120.0, 2.0);
        assert_eq!(hi.x + hi.w, hi_c.x + hi_c.w);
        assert!(hi.x > hi_c.x && hi.h < hi_c.h);
    }
}
