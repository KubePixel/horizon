//! The `create_item_entity` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A dropped `stack` is about to become an item entity at `position`
    /// (`IItemExtension.hasCustomEntity` and `createEntity`, asked where the drop spawns its
    /// item entity: a block's drops, a mob's or entity's `spawnAtLocation`, a player's thrown
    /// stack, a dispenser's). Set `entity_type` to the id of a mob type
    /// (`<mod>:<path>`, a content mod's or a vanilla one) and that mob is spawned at `position`
    /// in the item's place: no item entity exists, `entity_join_level` is told of the mob and
    /// not of an item. Leave it `None` and the item entity spawns as vanilla's. A type that
    /// is not a mob type of the level, or that fails to spawn, leaves the item entity to spawn.
    /// Only the `ItemPart`s attached to `stack`'s item are asked: an item with none costs one
    /// table lookup. Server-side only, with a read-only `Host`. Diverges from upstream: the
    /// replacement is named by its mob type, not built by the part.
    #[hook(
        side = "server",
        host = "read",
        contract = "listen",
        scope = "item",
        key = "stack",
        cancellable = false,
        neoforge = "IItemExtension.hasCustomEntity, IItemExtension.createEntity"
    )]
    fn create_item_entity();
}
