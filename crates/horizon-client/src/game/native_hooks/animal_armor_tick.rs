use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IItemExtension.onAnimalArmorTick`: a server tick of `stack`, the body armour mob
    /// `entity` of type `kind` wears. Only the parts of the stack's item hear it.
    #[inline(never)]
    pub(in crate::game) fn native_animal_armor_tick(
        &mut self,
        stack: &ItemStack,
        entity: u32,
        kind: &str,
    ) {
        self.fire_animal_armor_tick(stack, entity, kind);
    }

    /// The level in place's living mobs' body armour, each ticked once (`animal_armor_tick`).
    pub(in crate::game) fn native_animal_armor_ticks(&mut self) {
        use horizon_core::equipment_slot::EquipmentSlot;
        if !self.is_logical_server() {
            return;
        }
        let worn: Vec<_> = self
            .mobs
            .iter()
            .filter(|m| m.alive())
            .filter_map(|m| {
                let stack = m
                    .item_by_slot(EquipmentSlot::Body)
                    .filter(|s| s.count > 0)?;
                Some((m.id, m.kind.id.clone(), stack))
            })
            .collect();
        for (entity, kind, stack) in worn {
            self.native_animal_armor_tick(&stack, entity, &kind);
        }
    }
}
