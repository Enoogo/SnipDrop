// SPDX-License-Identifier: GPL-3.0-only
//! 工具栏绘制：把工具栏渲染到覆盖层像素图。
//! 按钮图标统一由 `crate::render::icon` 绘制（资源见 `assets/icons/ui/`），
//! 这里只负责背景、选中态与文字类控件。

use tiny_skia::{FillRule, GradientStop, LinearGradient, Paint, Pixmap, SpreadMode, Transform};

use crate::editor::{Gradient, Tool};
use crate::overlay::SelRect;
use crate::overlay::shape::rounded_rect;
use crate::overlay::toolbar::{Action, State, Toolbar};
use crate::overlay::ui::Ui;
use crate::render::icon::{self, Icon};
use crate::render::text::FontSpec;
use crate::theme::Palette;

use super::label::{LABEL_SIZE_BASE, centered_text, divider, fit_name, left_text};

/// 绘制工具栏到像素图。
pub fn render(pixmap: &mut Pixmap, bar: &Toolbar, state: &State, p: &Palette) {
    let ui = bar.ui;
    let gap = bar.gap;
    let first_h = bar.first.h;
    rounded_rect(pixmap, bar.rect, ui.f(23.0), p.container, Some(p.divider));

    // 组分隔线（EDT-16）：位置由布局按**可见元素**算出（整组隐藏时该线也不画），
    // 不再用写死的动作锚点查位置——那种写法在用户隐藏元素后要么锚点消失、要么位置错位。
    for x in &bar.dividers {
        divider(
            pixmap,
            x - gap / 2 - 1,
            bar.first.y + ui.px(7.0),
            first_h - ui.px(14.0),
            p,
        );
    }
    // 第二行分隔线（EDT-4 文本行 / EDT-23 水印行）：按当前行型的锚点找位置
    if let Some(second) = bar.second {
        for action in super::draw_water::divider_actions(state.second) {
            if let Some((r, _)) = bar.hits.iter().find(|(_, a)| a == action) {
                divider(
                    pixmap,
                    r.x - gap / 2 - 1,
                    second.y + ui.px(7.0),
                    second.h - ui.px(14.0),
                    p,
                );
            }
        }
    }

    for (r, action) in &bar.hits {
        // 悬停底色（EDT-10）：气泡出现前先给反馈；激活态自己画 accent_soft，会盖住这层
        if state.hover == Some(*action) {
            rounded_rect(pixmap, *r, ui.f(16.0), p.row_hover, None);
        }
        match *action {
            Action::Tool(tool) => {
                let active = state.tool == Some(tool);
                // 徽标形态下拉展开时格子保持高亮，让用户看出下拉是从这里开的（EDT-20）
                let open = tool == Tool::Number && state.badge_open;
                if active || open {
                    rounded_rect(pixmap, *r, ui.f(16.0), p.accent_soft, None);
                }
                let color = if active || open {
                    p.accent
                } else if tool == Tool::Highlight {
                    p.highlight_ink
                } else {
                    p.icon
                };
                let glyph = if tool == Tool::Number {
                    super::line::draw_corner_chevron(pixmap, crate::overlay::toolbar::badge_corner(*r, ui), color, ui);
                    super::badge_icon(state.badge_mark)
                } else {
                    super::tool_icon(tool)
                };
                draw_icon(pixmap, glyph, *r, color);
            }
            // ADR 0036：移动（指针）按钮：移动态高亮，绘制态置灰
            Action::Move => {
                let active = state.tool.is_none();
                if active {
                    rounded_rect(pixmap, *r, ui.f(16.0), p.accent_soft, None);
                }
                draw_icon(pixmap, Icon::Move, *r, if active { p.accent } else { p.icon });
            }
            Action::Color(i) => {
                let gradient = i >= crate::editor::GRADIENT_SWATCH;
                let enabled = !gradient || state.gradient_enabled;
                let color = if gradient { p.icon_dim } else { state.colors[i] };
                swatch(
                    pixmap,
                    *r,
                    color,
                    (gradient && enabled).then_some(&state.gradient),
                    i == state.color && enabled,
                    p,
                );
            }
            // 填充开关：仅当前工具或选中对象是矩形 / 椭圆时可用，否则置灰禁用
            Action::ToggleFill => {
                let enabled = state.fill_enabled;
                if enabled && state.filled {
                    rounded_rect(pixmap, *r, ui.f(16.0), p.accent_soft, None);
                }
                draw_icon(pixmap, Icon::Fill, *r, toggle_color(enabled, state.filled, p));
            }
            // 线型（EDT-18）：格子里画当前线型的真实样本 + 右侧下拉箭头；无描边对象时置灰
            Action::LineMenu => {
                let enabled = state.line_enabled;
                let on = !state.line_style.is_solid();
                if enabled && on {
                    rounded_rect(pixmap, *r, ui.f(16.0), p.accent_soft, None);
                }
                let color = toggle_color(enabled, on, p);
                // 样本让出右侧的箭头区（挤在一起会把线尾读成一个小点）
                let sample = SelRect {
                    w: r.w - ui.px(9.0),
                    ..*r
                };
                super::line::draw_sample(pixmap, sample, state.line_style, color, ui);
                super::line::draw_chevron(pixmap, *r, color, ui);
            }
            // 下拉选定的线型只经过 `apply_action` 落地，不会出现在工具栏命中区里
            Action::LineStyle(_) => {}
            // EDT-20：形态下拉同理（命中区由 `Toolbar::hit` 从序号格子的右下角折出）
            Action::BadgeMenu | Action::BadgeMark(_) => {}
            Action::Undo => draw_icon(pixmap, Icon::Undo, *r, if state.can_undo { p.icon } else { p.icon_dim }),
            Action::Redo => draw_icon(pixmap, Icon::Redo, *r, if state.can_redo { p.icon } else { p.icon_dim }),
            Action::Pin => draw_icon(pixmap, Icon::Pin, *r, p.icon),
            Action::Longshot => draw_icon(pixmap, Icon::Longshot, *r, p.icon),
            Action::Copy => draw_icon(pixmap, Icon::Copy, *r, p.icon),
            Action::Save => {
                rounded_rect(pixmap, *r, ui.f(16.), p.accent, None);
                draw_icon(pixmap, Icon::Save, *r, p.on_accent);
            }
            // OUT-2 / ADR 0041：快速保存（箭头落入托盘，与磁盘图标区分）
            Action::QuickSave => draw_icon(pixmap, Icon::QuickSave, *r, p.icon),
            // EDT-4：字体族按钮（展开/收起字体列表），名字过长截断加省略号
            Action::FontPick => {
                if state.font_open {
                    rounded_rect(pixmap, *r, ui.f(16.0), p.accent_soft, None);
                }
                let spec = FontSpec::new(ui.f(LABEL_SIZE_BASE));
                let color = if state.font_open { p.accent } else { p.text };
                let name = fit_name(&state.font_family, (r.w - ui.px(12.0)) as f32, &spec);
                left_text(pixmap, *r, ui.px(6.0), &name, &spec, color);
            }
            Action::ToggleBold => toggle_icon(pixmap, Icon::Bold, *r, state.bold, p, ui),
            Action::ToggleItalic => toggle_icon(pixmap, Icon::Italic, *r, state.italic, p, ui),
            Action::FontSmaller => draw_icon(pixmap, Icon::Minus, *r, p.icon),
            Action::FontLarger => draw_icon(pixmap, Icon::Plus, *r, p.icon),
            Action::FontSize => {
                let spec = FontSpec::new(ui.f(LABEL_SIZE_BASE));
                let text = format!("{}", state.font_size.round() as i32);
                centered_text(pixmap, *r, &text, &spec, p.text);
            }
            // EDT-23 水印第二行：分段按钮 + 透明度 / 间距滑杆（见 `draw_water`）
            Action::WaterKind(_)
            | Action::WaterTile(_)
            | Action::WaterPickImage
            | Action::WaterAlpha
            | Action::WaterGap => {
                super::draw_water::action(pixmap, *r, *action, state, p, ui);
            }
        }
    }
}

/// EDT-19 · 编辑器和设置页共用的色样。选中色用对比勾和外环，渐变按实际色标预览。
pub(crate) fn swatch(
    pm: &mut Pixmap,
    r: SelRect,
    color: [u8; 4],
    gradient: Option<&Gradient>,
    selected: bool,
    p: &Palette,
) {
    let size = r.w.min(r.h);
    let cx = r.x + r.w / 2;
    let cy = r.y + r.h / 2;
    let disc = |d: i32| SelRect {
        x: cx - d / 2,
        y: cy - d / 2,
        w: d,
        h: d,
    };
    if selected {
        rounded_rect(pm, disc(size), size as f32 / 2., p.accent, None);
        let d = size - (size / 7).max(2);
        rounded_rect(pm, disc(d), d as f32 / 2., p.container, None);
    }
    let d = (size * if selected { 68 } else { 78 } / 100).max(1);
    let r = disc(d);
    let rad = d as f32 / 2.;
    if let Some(g) = gradient {
        let stops = g
            .stops
            .iter()
            .enumerate()
            .map(|(i, c)| {
                GradientStop::new(
                    i as f32 / (g.stops.len() - 1) as f32,
                    tiny_skia::Color::from_rgba8(c[0], c[1], c[2], c[3]),
                )
            })
            .collect();
        if let Some(shader) = LinearGradient::new(
            tiny_skia::Point::from_xy(r.x as f32, (r.y + d) as f32),
            tiny_skia::Point::from_xy((r.x + d) as f32, r.y as f32),
            stops,
            SpreadMode::Pad,
            Transform::identity(),
        ) && let Some(path) = tiny_skia::PathBuilder::from_circle(cx as f32, cy as f32, rad)
        {
            pm.fill_path(
                &path,
                &Paint {
                    shader,
                    ..Default::default()
                },
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    } else {
        rounded_rect(pm, r, rad, color, Some(p.swatch_border));
    }
    if selected {
        let ink = crate::render::contrast_ink(gradient.map_or(color, |g| g.representative()));
        icon::draw(pm, Icon::Check, cx as f32, cy as f32, d as f32 * 0.83, ink);
    }
}

fn draw_icon(pixmap: &mut Pixmap, icon: Icon, r: SelRect, color: [u8; 4]) {
    let cx = r.x as f32 + r.w as f32 / 2.0;
    let cy = r.y as f32 + r.h as f32 / 2.0;
    icon::draw(pixmap, icon, cx, cy, r.w.min(r.h) as f32 * 0.88, color);
}

/// 开关类按钮的图标颜色：禁用置灰、开启用强调色、关闭用主色。
fn toggle_color(enabled: bool, on: bool, p: &Palette) -> [u8; 4] {
    if !enabled {
        p.icon_dim
    } else if on {
        p.accent
    } else {
        p.icon
    }
}

/// B / I 开关按钮：开启时强调底色 + 强调色图标。
fn toggle_icon(pixmap: &mut Pixmap, icon: Icon, r: SelRect, on: bool, p: &Palette, ui: Ui) {
    if on {
        rounded_rect(pixmap, r, ui.f(16.0), p.accent_soft, None);
    }
    draw_icon(pixmap, icon, r, if on { p.accent } else { p.icon });
}
