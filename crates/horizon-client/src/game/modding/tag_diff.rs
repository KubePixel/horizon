//! Which tags a reload changed, for `tags_changed` listeners (the route of
//! `IHolderSet.addInvalidationListener`): each side's last announced tag tables are kept, and the
//! next announcement diffs against them.
use super::Game;
use std::collections::{HashMap, HashSet};

type Table = HashMap<String, HashSet<String>>;
/// The block, item and fluid tag tables, by registry id.
type Tables = [(&'static str, Table); 3];
/// Server side, client side.
pub(in crate::game) type Snapshots = [Option<Tables>; 2];

/// The ids in `old` or `new` whose member sets differ (or that only one has), sorted.
pub(in crate::game) fn changed(old: &Table, new: &Table) -> Vec<String> {
    let mut out: Vec<String> = old
        .iter()
        .filter(|(id, members)| new.get(*id) != Some(*members))
        .map(|(id, _)| id.clone())
        .chain(new.keys().filter(|id| !old.contains_key(*id)).cloned())
        .collect();
    out.sort();
    out
}

impl Game<'_> {
    /// Tell `tags_changed` listeners, per registry, the tags that differ from this side's last
    /// announcement, right before `tags_updated`.
    pub(in crate::game) fn announce_tags_changed(&mut self, cause: mod_api::TagsUpdateCause) {
        if !mod_api::__private::listened(mod_api::HookId::TagsChanged) {
            return;
        }
        let (side, integrated) = match cause {
            mod_api::TagsUpdateCause::ClientPacketReceived { integrated_server } => {
                (1, integrated_server)
            }
            _ => (0, true),
        };
        let items = if side == 1 && !integrated {
            self.remote.as_ref().and_then(|r| r.tags.as_ref())
        } else {
            Some(self.items())
        };
        let Some(items) = items else {
            return;
        };
        let new: Tables = [
            ("minecraft:block", items.block_tags.clone()),
            ("minecraft:item", items.item_tags.clone()),
            ("minecraft:fluid", items.fluid_tags.clone()),
        ];
        let old = self.tag_snapshots[side].replace(new.clone());
        for (i, (registry, table)) in new.iter().enumerate() {
            let empty = Table::new();
            let before = old.as_ref().map_or(&empty, |o| &o[i].1);
            let tags = changed(before, table);
            if !tags.is_empty() {
                self.native_tags_changed(registry, cause, &tags);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_lists_added_removed_and_edited_tags_sorted() {
        let set = |m: &[&str]| m.iter().map(|s| s.to_string()).collect::<HashSet<_>>();
        let old = Table::from([
            ("a:same".into(), set(&["x"])),
            ("a:edit".into(), set(&["x"])),
            ("a:gone".into(), set(&["x"])),
        ]);
        let new = Table::from([
            ("a:same".into(), set(&["x"])),
            ("a:edit".into(), set(&["x", "y"])),
            ("a:new".into(), set(&[])),
        ]);
        assert_eq!(changed(&old, &new), ["a:edit", "a:gone", "a:new"]);
        assert!(changed(&new, &new).is_empty());
    }
}
