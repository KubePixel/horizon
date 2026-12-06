use super::*;

impl Game<'_> {
    /// Stacks `entity` wears outside the vanilla equipment slots, as a mod pushes them
    /// (`extra_worn_stacks`). The engine's worn-piece checks go through `extra_worn`, which
    /// caches this per tick.
    #[inline(never)]
    pub(in crate::game) fn native_extra_worn_stacks(
        &self,
        entity: mod_api::EntityRef,
        stacks: &mut Vec<ItemStack>,
    ) {
        self.fire_extra_worn_stacks(entity, stacks);
    }
}
