//! A dropped item entity destroyed by damage.
pub trait Hooks {
    /// NeoForge's `IItemExtension.onDestroyed`: a dropped item entity carrying `stack` was destroyed
    /// by damage of type `source` (`minecraft:on_fire`, `minecraft:lava`, `minecraft:cactus`, an
    /// explosion's type...): its health reached zero. Not told on despawn (see `item_despawn`), a
    /// void fall or a merge. Only the `ItemPart`s attached to `stack`'s item are told, on the server.
    /// `entity` is the item entity's id, told before its removal. Hurt by damage (`/damage`, a
    /// hit) or an explosion the entity is still in the level and `host` reads of it work; told from
    /// the item's own tick (fire, lava, cactus) the tick has lifted the items out of their list, so
    /// a read by id may not find it.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "item",
        key = "stack",
        version = 2,
        neoforge = "IItemExtension.onDestroyed"
    )]
    fn item_destroyed(stack: &ItemStack, source: &str, entity: u32);
}
