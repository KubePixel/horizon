//! The `item_lifespan` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IItemExtension.getEntityLifespan`: how many ticks a dropped `stack` lives
    /// before it despawns (`ItemEntity.tick`'s age check). `lifespan` arrives with vanilla's
    /// 6000; set it to another count. Asked once on the server when the item entity first
    /// ticks, and kept as the entity's own despawn age: the stack changing later does not ask
    /// again, and a client keeps 6000 for its prediction. [`Hooks::item_expire`] still sees the
    /// item when it reaches this age. Only the `ItemPart`s attached to `stack`'s item are
    /// asked; an item with no such part costs one table lookup.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "item",
        key = "stack",
        host = "read",
        neoforge = "IItemExtension.getEntityLifespan"
    )]
    fn item_lifespan();
}
