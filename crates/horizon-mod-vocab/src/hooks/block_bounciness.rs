//! The `block_bounciness` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IEntityExtension.getBlockBounciness`: the restitution the entity `entity` of
    /// type `kind` takes from the block `state` at `pos` it lands on. `factor` arrives as the
    /// block's own, after its `bounce_restitution` parts; change it for this entity (1.0 is
    /// slime). The same rules as `bounce_restitution` apply: the entity takes the larger of the
    /// factor and its own bounciness, a sneaking player or a `#minecraft:suppresses_bounce`
    /// block still does not bounce, a non-finite answer is ignored, and the answer must be pure
    /// (it is asked on both sides, and again when a move is replayed). Asked for the player and
    /// the mobs. Only the `EntityPart`s attached to the entity's type are asked; an entity type
    /// with no part costs one table lookup.
    #[hook(
        side = "both",
        contract = "collect",
        out = "factor",
        scope = "entity",
        key = "kind",
        host = "level",
        target = "horizon_client::game::native_hooks::block_bounciness::HitLevel<'_>::native_block_bounciness",
        neoforge = "IEntityExtension.getBlockBounciness"
    )]
    fn block_bounciness();
}
