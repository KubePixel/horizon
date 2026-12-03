use super::*;

impl Game<'_> {
    /// `IItemExtension.setDamage`: `stack` is about to store `damage` as its wear. Server-side.
    pub(in crate::game) fn native_set_damage(&mut self, stack: &ItemStack, damage: &mut i32) {
        self.fire_set_damage(stack, damage);
    }

    /// The one funnel for the engine's writes of a stack's damage: the item parts may replace the
    /// value, which is then kept in `0..=max_damage`. An item with no part costs one table lookup
    /// and stores `damage` as given.
    pub(in crate::game) fn set_stack_damage(&mut self, stack: &mut ItemStack, damage: u32) {
        if !mod_api::__private::item_listens(mod_api::HookId::SetDamage, &stack.item) {
            stack.damage = damage;
            return;
        }
        let mut value = damage.min(i32::MAX as u32) as i32;
        self.native_set_damage(stack, &mut value);
        let max = horizon_client::stations::max_damage(self.items(), stack).max(0);
        stack.damage = value.clamp(0, max) as u32;
    }
}

impl Game<'_> {
    /// A station's computed result stores its damage through the funnel too.
    pub(in crate::game) fn funnel_result_damage(&mut self, result: &mut Option<ItemStack>) {
        if let Some(stack) = result {
            let damage = stack.damage;
            self.set_stack_damage(stack, damage);
        }
    }
}
