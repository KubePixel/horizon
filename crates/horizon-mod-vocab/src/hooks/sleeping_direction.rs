//! The `sleeping_direction` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The way the player `entity` (a [`LivingRef`]) lies in the bed at `pos` (Fabric's
    /// `EntitySleepEvents.MODIFY_SLEEPING_DIRECTION`, vanilla `LivingEntity.getBedOrientation`).
    /// `direction` arrives holding the bed's `facing`, from its foot to its head, or `None` for
    /// a block without one (a mod's own bed); set the way the sleeper lies. It places the bed's
    /// foot when the player tries to sleep (the reach and obstruction checks) and turns the
    /// player's model and camera while they sleep. Asked for the player in place. Read-only.
    /// Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        host = "read",
        cancellable = false,
        neoforge = "none (NeoForge has no such event)",
        fabric = "EntitySleepEvents.MODIFY_SLEEPING_DIRECTION"
    )]
    fn sleeping_direction();
}
