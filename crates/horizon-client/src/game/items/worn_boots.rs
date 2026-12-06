use super::*;

impl Game<'_> {
    /// Whether the feet slot of `armor` lets a player walk on powder snow: vanilla's leather boots,
    /// as the item's parts answer `can_walk_on_powdered_snow`. A stack the player `entity` wears
    /// outside the armour slots (`extra_worn_stacks`) counts the same, wherever it is worn.
    // shortcut: players only; mobs and armor stands keep vanilla's leather-boots test until their
    // movement can reach the parts.
    pub(crate) fn feet_walk_on_powder_snow(
        &self,
        armor: &[Option<ItemStack>; 4],
        entity: u32,
    ) -> bool {
        let extra = self.extra_worn(entity);
        armor[3]
            .iter()
            .chain(&extra)
            .filter(|s| s.count > 0)
            .any(|piece| {
                let mut walks = piece.item.as_ref() == "minecraft:leather_boots";
                self.native_can_walk_on_powdered_snow(piece, &mut walks);
                walks
            })
    }
}
