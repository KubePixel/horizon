use super::*;

impl Game<'_> {
    /// Whether the feet slot of `armor` lets a player walk on powder snow: vanilla's leather boots,
    /// as the item's parts answer `can_walk_on_powdered_snow`.
    // shortcut: players only; mobs and armor stands keep vanilla's leather-boots test until their
    // movement can reach the parts.
    pub(crate) fn feet_walk_on_powder_snow(&self, armor: &[Option<ItemStack>; 4]) -> bool {
        let Some(feet) = armor[3].as_ref().filter(|s| s.count > 0) else {
            return false;
        };
        let mut walks = feet.item.as_ref() == "minecraft:leather_boots";
        self.native_can_walk_on_powdered_snow(feet, &mut walks);
        walks
    }
}
