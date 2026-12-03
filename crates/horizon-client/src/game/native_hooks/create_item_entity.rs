use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IItemExtension.createEntity`: a dropped `stack` is about to become an item entity at
    /// `position`. Set `entity_type` to a mob type and that mob spawns instead.
    pub(in crate::game) fn native_create_item_entity(
        &mut self,
        stack: &ItemStack,
        position: [f64; 3],
        entity_type: &mut Option<String>,
    ) {
        self.fire_create_item_entity(stack, position, entity_type);
    }

    /// Whether the item parts of `stack` replaced the item entity with a mob of their own
    /// (`hasCustomEntity` and `createEntity`), which is spawned at `position`. An item with no
    /// part, and a client, cost one table lookup at most.
    pub(in crate::game) fn item_replaced_by_entity(
        &mut self,
        stack: &ItemStack,
        position: [f64; 3],
    ) -> bool {
        if self.remote.is_some()
            || !mod_api::__private::item_listens(mod_api::HookId::CreateItemEntity, &stack.item)
        {
            return false;
        }
        let mut entity_type = None;
        self.native_create_item_entity(stack, position, &mut entity_type);
        let Some(kind) = entity_type else {
            return false;
        };
        let block = position.map(|v| v.floor() as i32);
        let Some(id) = self.spawn_mob_at(&kind, (block[0], block[1], block[2]), false) else {
            return false;
        };
        if let Some(mob) = self.mobs.iter_mut().find(|mob| mob.id == id) {
            mob.position = horizon_core::geometry::Vec3::new(position[0], position[1], position[2]);
        }
        true
    }
}
