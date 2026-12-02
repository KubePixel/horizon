use super::*;

impl Game<'_> {
    /// `IItemExtension.onGlideDamage`: the equipped `stack` in `slot` would take `damage`
    /// durability points of glide wear; its item's parts may replace or zero them. Server-side.
    #[inline(never)]
    pub(in crate::game) fn native_glide_damage(
        &mut self,
        call: mod_api::__private::GlideDamageCall<'_>,
    ) {
        self.fire_glide_damage(call);
    }

    /// The glide wear of `stack` in equipment slot index `slot` (armor 0 head to 3 feet, 4 main
    /// hand, 5 off hand) after its item's parts were asked; `points` is vanilla's.
    pub(in crate::game) fn glide_damage_points(
        &mut self,
        stack: &ItemStack,
        slot: usize,
        points: u32,
    ) -> u32 {
        if !mod_api::__private::item_listens(mod_api::HookId::GlideDamage, &stack.item) {
            return points;
        }
        let Ok(api_stack) = stack.try_into_api() else {
            return points;
        };
        let slot = ["head", "chest", "legs", "feet", "mainhand", "offhand"][slot];
        let entity = self.effect_living_ref(None);
        let mut damage = points;
        self.native_glide_damage(mod_api::__private::GlideDamageCall {
            stack: &api_stack,
            slot,
            entity,
            damage: &mut damage,
        });
        damage
    }
}
