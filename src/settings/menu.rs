// SPDX-License-Identifier: GPL-3.0-only
//! PIN-3 / OUT-5 两类图片窗口共享菜单项顺序与可见性。
use crate::i18n::{OverlayKey as O, SettingsKey as K};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MenuAction {
    Edit,
    Copy,
    Save,
    Reset,
    Arrange,
    Close,
    CloseAll,
}
impl MenuAction {
    pub const ALL: [Self; 7] = [
        Self::Edit,
        Self::Copy,
        Self::Save,
        Self::Reset,
        Self::Arrange,
        Self::Close,
        Self::CloseAll,
    ];
    pub fn command(self) -> usize {
        41001 + self as usize
    }
    pub fn icon(self) -> crate::render::icon::Icon {
        use crate::render::icon::Icon;
        match self {
            Self::Edit => Icon::Freehand,
            Self::Copy => Icon::Copy,
            Self::Save => Icon::Save,
            Self::Close => Icon::Cross,
            Self::CloseAll => Icon::Delete,
            Self::Reset => Icon::Undo,
            Self::Arrange => Icon::Toolbar,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Edit => O::PinMenuEdit.text(),
            Self::Copy => O::PinMenuCopy.text(),
            Self::Save => O::PinMenuSave.text(),
            Self::Reset => K::PinReset.text(),
            Self::Arrange => K::DropArrange.text(),
            Self::Close => O::PinMenuClose.text(),
            Self::CloseAll => O::PinMenuCloseAll.text(),
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MenuConfig {
    pub order: Vec<MenuAction>,
    pub hidden: Vec<MenuAction>,
}
impl MenuConfig {
    pub fn items(&self) -> Vec<MenuAction> {
        let mut out = Vec::new();
        for action in self.order.iter().copied().chain(MenuAction::ALL) {
            if !out.contains(&action) {
                out.push(action)
            }
        }
        out
    }
    pub fn toggle(&mut self, id: MenuAction) {
        if self.hidden.contains(&id) {
            self.hidden.retain(|a| *a != id)
        } else {
            self.hidden.push(id)
        }
    }
    pub fn visible(&self, drop: bool) -> Vec<MenuAction> {
        self.items()
            .into_iter()
            .filter(|id| !self.hidden.contains(id) && *id != if drop { MenuAction::Reset } else { MenuAction::Arrange })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_items_keep_order_but_unique_commands_are_local() {
        use MenuAction::*;
        let mut m = MenuConfig {
            order: vec![Save, Save, Arrange, Reset],
            hidden: vec![Edit],
        };
        assert_eq!(m.visible(true), [Save, Arrange, Copy, Close, CloseAll]);
        assert_eq!(m.visible(false), [Save, Reset, Copy, Close, CloseAll]);
        m.toggle(Edit);
        assert!(m.visible(true).contains(&Edit));
    }
}
