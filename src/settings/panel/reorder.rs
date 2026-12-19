// SPDX-License-Identifier: GPL-3.0-only
//! EDT-16 手柄拖动。仅在松手时保存，Esc、失去捕获或拖出列表均不改变配置。
use super::{
    Panel,
    controls::{RowId, Section, toolbar_layout as list},
};
use crate::{
    overlay::geometry::SelRect,
    settings::{ToolbarConfig, ToolbarGroup},
};
use windows::Win32::UI::{
    Input::KeyboardAndMouse::{GetCapture, ReleaseCapture, SetCapture},
    WindowsAndMessaging::*,
};

const TIMER: usize = 61;

#[derive(Clone, Copy)]
enum Drag {
    Scroll(i32),
    Move { source: RowId, x: i32, y: i32 },
}

#[derive(Default)]
pub(super) struct State {
    pub(super) offset: usize,
    wheel: i32,
    pressed_y: i32,
    drag: Option<Drag>,
    target: Option<RowId>,
}

fn group(id: RowId) -> Option<ToolbarGroup> {
    match id {
        RowId::ToolbarGroup(g) => Some(g),
        RowId::Toolbar(t) => Some(t.group()),
        _ => None,
    }
}

impl State {
    pub(super) fn source(&self) -> Option<RowId> {
        match self.drag {
            Some(Drag::Move { source, .. }) => Some(source),
            _ => None,
        }
    }

    fn scroll(&mut self, delta: i32) {
        self.offset = self
            .offset
            .saturating_add_signed(delta as isize)
            .min(list::max_scroll());
    }

    fn choose(&mut self, cfg: &ToolbarConfig, s: f32, x: i32, y: i32) {
        let Some(source) = self.source() else {
            return;
        };
        self.drag = Some(Drag::Move { source, x, y });
        self.target = None;
        let left = (super::controls::NAV_W + super::controls::PAD) as f32 * s;
        let right = (super::controls::W - super::controls::PAD - 8) as f32 * s;
        if x < left as i32 || x >= right as i32 {
            return;
        }
        let i = (y - list::top(s)).div_euclid(list::row_h(s)) as usize;
        if i >= list::VISIBLE {
            return;
        }
        let ids = list::order(cfg);
        let dest = ids[self.offset + i];
        let g = group(dest).unwrap();
        self.target = match source {
            RowId::ToolbarGroup(src) if src != g => Some(RowId::ToolbarGroup(g)),
            RowId::Toolbar(src) if src.group() == g && source != dest && matches!(dest, RowId::Toolbar(_)) => {
                Some(dest)
            }
            _ => None,
        };
    }

    pub(super) fn marker(&self, cfg: &ToolbarConfig) -> Option<(RowId, bool)> {
        let (src, dest) = (self.source()?, self.target?);
        let rows = list::order(cfg);
        let index = |id| rows.iter().position(|r| *r == id);
        let after = index(src)? < index(dest)?;
        if after && let RowId::ToolbarGroup(g) = dest {
            return Some((RowId::Toolbar(*cfg.slots(g).last()?), true));
        }
        Some((dest, after))
    }

    fn commit(&mut self, cfg: &mut ToolbarConfig) -> bool {
        match (self.source(), self.target) {
            (Some(RowId::ToolbarGroup(a)), Some(RowId::ToolbarGroup(b))) => cfg.move_group(a, b),
            (Some(RowId::Toolbar(a)), Some(RowId::Toolbar(b))) => cfg.move_slot(a, b),
            _ => false,
        }
    }
}

pub(super) fn scrollbar(panel: &Panel) -> (SelRect, SelRect) {
    let s = panel.scale;
    let track = SelRect {
        x: panel.content_w() - (23. * s) as i32,
        y: list::top(s),
        w: (6. * s) as i32,
        h: list::row_h(s) * list::VISIBLE as i32,
    };
    let max = list::max_scroll() as i32;
    let h = track.h * list::VISIBLE as i32 / (max + list::VISIBLE as i32);
    let thumb = SelRect {
        y: track.y + (track.h - h) * panel.reorder.offset as i32 / max.max(1),
        h,
        ..track
    };
    (track, thumb)
}

fn update(panel: &mut Panel, x: i32, y: i32) {
    match panel.reorder.drag {
        Some(Drag::Scroll(grab)) => {
            let (track, thumb) = scrollbar(panel);
            let travel = (track.h - thumb.h).max(1);
            let pos = (y - grab - track.y).clamp(0, travel);
            panel.reorder.offset = ((pos * list::max_scroll() as i32 + travel / 2) / travel) as usize;
        }
        Some(Drag::Move { .. }) => panel.reorder.choose(&panel.config.toolbar, panel.scale, x, y),
        None => {}
    }
}

fn begin(panel: &mut Panel, x: i32, y: i32) -> bool {
    let s = panel.scale;
    let (track, thumb) = scrollbar(panel);
    if y < track.y || y >= track.y + track.h {
        return false;
    }
    if (x - track.x - track.w / 2).abs() <= (9. * s) as i32 {
        let grab = if y >= thumb.y && y < thumb.y + thumb.h {
            y - thumb.y
        } else {
            thumb.h / 2
        };
        panel.reorder.drag = Some(Drag::Scroll(grab));
        update(panel, x, y);
    } else {
        let left = ((super::controls::NAV_W + super::controls::PAD) as f32 * s) as i32;
        if x < left || x >= left + (list::HANDLE * s) as i32 {
            return false;
        }
        let i = panel.reorder.offset + ((y - track.y) / list::row_h(s)) as usize;
        let source = list::order(&panel.config.toolbar)[i];
        panel.reorder.pressed_y = y;
        panel.reorder.drag = Some(Drag::Move { source, x, y });
    }
    panel.hover = None;
    unsafe {
        let _ = SetCapture(panel.hwnd);
        if panel.reorder.source().is_some() {
            let _ = SetTimer(Some(panel.hwnd), TIMER, 115, None);
        }
    }
    true
}

pub(super) fn message(panel: &mut Panel, msg: u32, wp: usize, lp: isize) -> bool {
    if panel.section != Section::Toolbar || panel.help.is_some() {
        return false;
    }
    let (x, y) = (lp as i16 as i32, (lp >> 16) as i16 as i32);
    let dragging = panel.reorder.drag.is_some();
    match msg {
        WM_LBUTTONDOWN if !dragging => return begin(panel, x, y),
        WM_MOUSEWHEEL | WM_TIMER if msg == WM_MOUSEWHEEL || wp == TIMER && dragging => {
            if msg == WM_MOUSEWHEEL {
                panel.reorder.wheel += (wp >> 16) as i16 as i32;
                let steps = panel.reorder.wheel / 120;
                panel.reorder.wheel %= 120;
                panel.reorder.scroll(-3 * steps);
            } else if let Some(Drag::Move { y, .. }) = panel.reorder.drag {
                let (track, _) = scrollbar(panel);
                if (y - panel.reorder.pressed_y).abs() < (4. * panel.scale) as i32 {
                    return false;
                }
                let edge = (18. * panel.scale) as i32;
                if y < track.y + edge {
                    panel.reorder.scroll(-1);
                } else if y >= track.y + track.h - edge {
                    panel.reorder.scroll(1);
                } else {
                    return false;
                }
            }
            panel.hover = None;
            if let Some(Drag::Move { x, y, .. }) = panel.reorder.drag {
                update(panel, x, y);
            }
        }
        WM_MOUSEMOVE if dragging => update(panel, x, y),
        WM_CAPTURECHANGED | WM_CANCELMODE | WM_LBUTTONUP | WM_KEYDOWN if dragging => {
            if msg == WM_KEYDOWN && wp != 0x1b {
                return false;
            }
            if msg == WM_LBUTTONUP {
                update(panel, x, y);
                panel.config_dirty |= panel.reorder.commit(&mut panel.config.toolbar);
            }
            panel.reorder.drag = None;
            panel.reorder.target = None;
            unsafe {
                let _ = KillTimer(Some(panel.hwnd), TIMER);
                if msg != WM_CAPTURECHANGED && GetCapture() == panel.hwnd {
                    let _ = ReleaseCapture();
                }
            }
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::ToolbarSlot as S;
    #[test]
    fn drags_only_reorder_peers_and_can_move_whole_groups() {
        let mut cfg = ToolbarConfig::default();
        let mut state = State::default();
        let y = |i| list::top(1.) + list::row_h(1.) * i + 20;
        let slot = RowId::Toolbar(S::Move);
        state.drag = Some(Drag::Move {
            source: slot,
            x: 220,
            y: y(1),
        });
        state.choose(&cfg, 1., 220, y(6));
        assert!(state.commit(&mut cfg));
        assert_eq!(cfg.slots(ToolbarGroup::Tools)[5], S::Move);
        state.scroll(10);
        state.choose(&cfg, 1., 220, y(4));
        assert!(!state.commit(&mut cfg));
        state.drag = Some(Drag::Move {
            source: RowId::ToolbarGroup(ToolbarGroup::Tools),
            x: 220,
            y: y(0),
        });
        state.scroll(100);
        state.choose(&cfg, 1., 220, y(10));
        assert!(state.commit(&mut cfg));
        assert_eq!(cfg.groups()[4], ToolbarGroup::Tools);
        assert_eq!(cfg.slots(ToolbarGroup::Tools)[5], S::Move);
        assert!(cfg.hidden.is_empty());
    }
}
