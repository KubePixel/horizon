//! The `entity_classification` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IEntityExtension.getClassification`: the spawning category of the entity
    /// `entity` of type `kind`. `category` arrives as its type's own; change it to give this
    /// entity another. Only the `EntityPart`s attached to the entity's type are asked, where
    /// `Host::entity_classification` computes the answer; an entity type with no part costs one
    /// table lookup. Natural spawning's per-category caps still count by the type's category.
    /// Server-side, read-only `Host`.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "entity",
        key = "kind",
        host = "read",
        neoforge = "IEntityExtension.getClassification"
    )]
    fn classification();
}
