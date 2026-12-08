//! The `entity_can_glide` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Whether the player `entity` (a [`LivingRef`]) may glide with what it wears or holds now
    /// (Fabric's `EntityElytraEvents.ALLOW`, vanilla `LivingEntity.canGlide`): asked when a
    /// glide would start and on every tick of one. Set `cancel` and the player cannot start
    /// gliding, and a glide in progress ends this tick, as when the elytra is taken off. It runs
    /// inside the player's tick, so the game is read-only there. Mobs are not asked. Server-side.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        host = "read",
        cancellable = true,
        neoforge = "none (NeoForge has no such event)",
        fabric = "EntityElytraEvents.ALLOW"
    )]
    fn entity_can_glide();
}
