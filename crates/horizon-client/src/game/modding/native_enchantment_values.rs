//! `EnchantmentHelper.modify*` for native server mods: a stack's enchantment value effects
//! run over a number (`enchantment_modify_value`).
use super::Game;
use horizon_items::items::ItemStack;
use mod_api::EntityRef;

impl Game<'_> {
    /// `EnchantmentHelper.modify*`: `stack`'s enchantments' value effects of
    /// `effect_component` over `base`, against `victim`. Pure: the level's random is
    /// copied, so nothing advances.
    pub(super) fn enchantment_modify_value(
        &self,
        stack: &ItemStack,
        effect_component: &str,
        base: f32,
        victim: Option<EntityRef>,
    ) -> f32 {
        let victim_type = victim
            .and_then(|v| self.native_entity_target(v))
            .map(|t| self.target_type(t));
        let ctx = horizon_client::enchant::EffectContext {
            items: Some(world_items!(self)),
            tool: Some(&stack.item),
            this: victim_type.as_deref().filter(|t| !t.is_empty()),
            ..Default::default()
        };
        let mut random = self.world.random.clone();
        world_stations!(self).enchantments.modify_value(
            Some(&self.item_combat_stack(stack)),
            effect_component,
            &ctx,
            &mut random,
            base,
        )
    }
}
