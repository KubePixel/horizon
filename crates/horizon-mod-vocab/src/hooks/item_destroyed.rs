//! A dropped item entity destroyed by damage.
pub trait Hooks {
    /// NeoForge's `IItemExtension.onDestroyed`: a dropped item entity carrying `stack` was destroyed
    /// by damage of type `source` (`minecraft:on_fire`, `minecraft:lava`, `minecraft:cactus`, an
    /// explosion's type...): its health reached zero. Not told on despawn (see `item_despawn`), a
    /// void fall or a merge. Only the `ItemPart`s attached to `stack`'s item are told, on the server.
    /// The entity is not an argument.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "item",
        key = "stack",
        neoforge = "IItemExtension.onDestroyed"
    )]
    fn item_destroyed(stack: &ItemStack, source: &str);
}
