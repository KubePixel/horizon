//! The `copy_attachments_from` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IEntityExtension.copyAttachmentsFrom`: the entity `entity` of type `kind` took
    /// over the attachments of `from` (an entity id; it may no longer resolve), because a player
    /// respawned (`was_death` true), a player changed level (false), or a mob converted into
    /// another type (false). The store's own copy rules have run first (`copy_on_death`, or every
    /// entry with a codec for a conversion), so the part adjusts the result: it can copy a
    /// value the rules left behind, or reset one. Only the `EntityPart`s attached to the new
    /// entity's type are asked; an entity type with no part costs one table lookup.
    /// Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "entity",
        key = "kind",
        neoforge = "IEntityExtension.copyAttachmentsFrom"
    )]
    fn copy_attachments_from();
}
