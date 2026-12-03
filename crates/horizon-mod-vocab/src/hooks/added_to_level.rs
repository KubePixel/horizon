//! The `added_to_level` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IEntityExtension.onAddedToLevel`: `entity` of type `kind` is now in the
    /// server level. Told once, right after `entity_join_level` when no mod kept it out, with the
    /// entity already in the level's lists (its handle resolves). Only the `EntityPart`s attached
    /// to its type are asked; an entity type with no part costs one table lookup. Unlike the
    /// global event it cannot cancel. Server-side, read-only `Host`.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "entity",
        key = "kind",
        host = "read",
        neoforge = "IEntityExtension.onAddedToLevel"
    )]
    fn added_to_level();
}
