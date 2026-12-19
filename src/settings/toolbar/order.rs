// SPDX-License-Identifier: GPL-3.0-only
//! EDT-16 稳定键只用于排序。成员始终由内置清单决定，旧键、重复键均不产生额外控件。
use super::{ToolbarConfig, ToolbarGroup as Group, ToolbarSlot as Slot};

impl Group {
    fn key(self) -> &'static str {
        match self {
            Self::Tools => "tools",
            Self::Colors => "colors",
            Self::Edit => "edit",
            Self::Output => "output",
            Self::File => "file",
        }
    }
}

fn rank(keys: &[String], key: &str) -> usize {
    keys.iter().position(|s| s == key).unwrap_or(usize::MAX)
}

fn relocate<T: Copy + Eq>(items: &mut Vec<T>, from: T, to: T) -> bool {
    let (Some(a), Some(b)) = (
        items.iter().position(|v| *v == from),
        items.iter().position(|v| *v == to),
    ) else {
        return false;
    };
    if a == b {
        return false;
    }
    items.remove(a);
    items.insert(b, from);
    true
}

impl ToolbarConfig {
    pub(crate) fn groups(&self) -> [Group; 5] {
        let mut groups = Group::ALL;
        groups.sort_by_key(|g| rank(&self.group_order, g.key()));
        groups
    }
    pub(crate) fn slots(&self, group: Group) -> Vec<Slot> {
        let mut slots = group.slots().to_vec();
        if !self.slot_order.is_empty() {
            slots.sort_by_key(|s| rank(&self.slot_order, s.key()));
        }
        slots
    }
    pub(crate) fn move_group(&mut self, from: Group, to: Group) -> bool {
        let mut order = self.groups().to_vec();
        if !relocate(&mut order, from, to) {
            return false;
        }
        self.group_order = order.into_iter().map(|g| g.key().into()).collect();
        true
    }
    pub(crate) fn move_slot(&mut self, from: Slot, to: Slot) -> bool {
        if from.group() != to.group() {
            return false;
        }
        let mut order = self.slots(from.group());
        if !relocate(&mut order, from, to) {
            return false;
        }
        self.slot_order.retain(|key| !order.iter().any(|s| s.key() == key));
        self.slot_order.extend(order.into_iter().map(|s| s.key().to_owned()));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_moves_survive_reload_and_preserve_visibility() {
        let mut c = ToolbarConfig::default();
        c.set_visible(Slot::Copy, false);
        assert!(!c.move_slot(Slot::Copy, Slot::Pin));
        assert!(c.move_slot(Slot::Save, Slot::Copy));
        assert!(c.move_slot(Slot::Color(2), Slot::Color(0)));
        assert!(c.move_group(Group::File, Group::Tools));
        let c: ToolbarConfig = toml::from_str(&toml::to_string(&c).unwrap()).unwrap();
        assert_eq!(c.groups()[0], Group::File);
        assert_eq!(c.slots(Group::File), [Slot::Save, Slot::Copy, Slot::QuickSave]);
        assert_eq!(c.first_visible_color(), Some(2));
        assert!(!c.visible(Slot::Copy));
    }
    #[test]
    fn stale_and_duplicate_keys_do_not_hide_or_duplicate_tools() {
        let c: ToolbarConfig =
            toml::from_str("group_order=['file','old','file']\nslot_order=['file.save','edit.undo','file.save']")
                .unwrap();
        assert_eq!(
            c.groups(),
            [Group::File, Group::Tools, Group::Colors, Group::Edit, Group::Output]
        );
        assert_eq!(c.slots(Group::File), [Slot::Save, Slot::Copy, Slot::QuickSave]);
        assert_eq!(c.slots(Group::Edit)[0], Slot::Undo);
    }
}
