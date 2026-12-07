//! The `bed_occupation` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The bed whose head is at `pos` in `dimension` is about to be marked
    /// `occupied` or freed: a player or a villager lying down or getting up
    /// (`LivingEntity.startSleeping` / `stopSleeping`; Fabric's
    /// `EntitySleepEvents.SET_BED_OCCUPATION_STATE`). Set `canceled` when the
    /// mod handled it, for a bed block of its own without vanilla's
    /// `occupied` property: the game then leaves the block alone. Uncancelled,
    /// a vanilla bed takes the new `occupied` value. Server-side.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "canceled",
        cancellable = true,
        fabric = "EntitySleepEvents.SET_BED_OCCUPATION_STATE"
    )]
    fn bed_occupation();
}
