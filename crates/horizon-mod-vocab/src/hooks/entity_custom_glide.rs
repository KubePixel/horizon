//! The `entity_custom_glide` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Whether the player `entity` (a [`LivingRef`]) may glide without a glider worn or held
    /// (Fabric's `EntityElytraEvents.CUSTOM`): asked when a glide would start and on every tick of
    /// one, only while it wears no glider. Set `glide` to `Some(true)` to let it glide as with an
    /// elytra (nothing wears out); `entity_can_glide` may still refuse it. It runs inside the
    /// player's tick, so the game is read-only there. Asked on the server, so a remote client's
    /// own prediction does not start the glide. Mobs are not asked. Server-side.
    #[hook(
        side = "server",
        contract = "replace",
        out = "glide",
        host = "read",
        neoforge = "none (NeoForge has no such event)",
        fabric = "EntityElytraEvents.CUSTOM"
    )]
    fn entity_custom_glide();
}
