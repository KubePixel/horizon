//! The `allow_bed` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Whether the block `state` at `pos` is a bed for the player `entity` (a [`LivingRef`])
    /// lying or about to lie there (Fabric's `EntitySleepEvents.ALLOW_BED`, vanilla
    /// `LivingEntity.checkBedExists` and `startSleeping`'s bed check). `is_bed` arrives holding
    /// the game's answer, a bed block; set it either way. A block a mod takes for a bed (a
    /// sleeping bag, a hammock) gives the player a place to lie, at the top of its own shape,
    /// when `start_sleeping` puts them there; it keeps them asleep each tick and stands them up
    /// beside it. A refused bed keeps the player standing, and one asleep in it gets up. Asked
    /// for the player in place and the guests; villagers keep the game's answer. Read-only.
    /// Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        host = "read",
        cancellable = false,
        neoforge = "none (NeoForge has no such event)",
        fabric = "EntitySleepEvents.ALLOW_BED"
    )]
    fn allow_bed();
}
