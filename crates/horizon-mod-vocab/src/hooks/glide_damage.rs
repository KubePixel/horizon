//! The wear of a gliding item.
pub trait Hooks {
    /// NeoForge's `IItemExtension.onGlideDamage` (26.3's naming may differ): asked when the equipped
    /// item `stack` of the player's slot `slot` (`head`, `chest`, `legs`, `feet`, `mainhand` or
    /// `offhand`) would take its glide damage (`LivingEntity.updateFallFlying`: once every 20 glide
    /// ticks, never in creative). `damage` starts at the durability points vanilla takes, 1; set it
    /// to another number to replace the damage, or 0 to cancel it. Unbreaking and the item's own
    /// rules still apply to what is left. Only the `ItemPart`s attached to `stack`'s item are asked,
    /// on the server, for the window's player and the LAN guests. `entity` is the wearer.
    #[hook(
        side = "server",
        contract = "listen",
        version = 2,
        scope = "item",
        key = "stack",
        neoforge = "IItemExtension.onGlideDamage"
    )]
    fn glide_damage(stack: &ItemStack, slot: &str, entity: Option<LivingRef>, damage: &mut u32);
}
