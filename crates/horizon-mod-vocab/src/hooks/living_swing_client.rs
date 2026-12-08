//! The `living_swing_client` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A living entity `entity` of type `kind` is about to start a swing of `hand` on this client
    /// (`LivingEntity.swing`): the window's own player for an attack, a use or a swing the server
    /// asked for, once its held item's `on_entity_swing` let it; any other player or mob from the
    /// server's swing packet. Set `canceled` and no swing starts: no arm animation, and for the
    /// own player no swing packet either. A swing that is already in its first half does not
    /// restart, but is still asked. Neither NeoForge nor Fabric has an event here; Fabric mods
    /// (HoldMyItems, Sounds) mixin into `LivingEntity.swing`. The server's view of a guest's
    /// swing is `player_arm_swing`. Client-side.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "canceled",
        neoforge = "none (vanilla LivingEntity.swing)",
        cancellable = true
    )]
    fn living_swing_client();
}
