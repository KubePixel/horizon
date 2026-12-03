//! The `removed_from_level` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IEntityExtension.onRemovedFromLevel`: the entity `entity` (its id) of type
    /// `kind` has left the server level, for whatever reason (killed, picked up, despawned,
    /// unloaded with its chunk). Told once, with `entity_leave_level`, only for an entity whose
    /// join was told; it is no longer in the level's lists, so its handle does not resolve. Only
    /// the `EntityPart`s attached to its type are asked; an entity type with no part costs one
    /// table lookup. Server-side, read-only `Host`.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "entity",
        key = "kind",
        host = "read",
        neoforge = "IEntityExtension.onRemovedFromLevel"
    )]
    fn removed_from_level();
}
