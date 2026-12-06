//! Host method declarations; access defaults and game forwarders are generated.
#![allow(unused_variables)]
use crate::*;

/// The server host's methods of the `mod_enchantments` area.
#[horizon_mod_api_macros::host_area]
pub trait ModEnchantmentsServerHost {
    /// Side: server. Ask `get_enchantment_level_for` with the wearer `owner`
    /// and the caller's `mod_slot` named, so a mod can apply a per-wearer
    /// level. Call this from the mod's own equip moment; the engine's
    /// ordinary stack reads keep using `get_enchantment_level`.
    ///
    /// Not on wasm: `enchantments` is a list the call edits in place, and Wire lends a guest no
    /// borrowed `&mut` list; a wasm mod still hears `get_enchantment_level_for` as a hook.
    #[access(WorldOnly)]
    fn enchantment_level_for(
        &self,
        owner: EntityRef,
        mod_slot: Option<&str>,
        stack: &ItemStack,
        target: Option<&Identifier>,
        enchantments: &mut ItemEnchantments,
    );
    /// Side: server.
    /// Runs the value effects of `effect_component` (`minecraft:damage`,
    /// `minecraft:knockback`, `minecraft:item_damage`...) of every enchantment on `stack`
    /// over `base`, as vanilla's `EnchantmentHelper.modifyDamage`, `modifyKnockback` and
    /// the other `EnchantmentHelper.modify*` do: each enchantment's value effects in
    /// order, their requirements judged against `victim` (the entity the effect is
    /// "this" for; None when there is none) and `stack`'s item, at the levels the stack
    /// holds (`get_enchantment_level` answers included). Pure: it draws from a copy of the
    /// level's random, so the same call twice gives the same value, and mutates nothing.
    /// Returns `base` for a component no enchantment on the stack has, and for a stale
    /// `victim` entity it treats as none. A mod's custom
    /// `register_enchantment_damage_effects` nodes are not run (they need an attacker).
    #[access(WorldOnly)]
    fn enchantment_modify_value(
        &self,
        stack: &ItemStack,
        effect_component: &str,
        base: f32,
        victim: Option<EntityRef>,
    ) -> f32;
}
