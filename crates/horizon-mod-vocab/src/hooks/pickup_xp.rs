//! The `pickup_xp` hook: declarations the mod API generator reads (see `hooks/mod.rs`).
// catalog-order: 0212

pub trait Hooks {
    /// Before `player` picks up orb `orb` in `dimension`. Mutations to `value`,
    /// `count` and `delay` take effect only when not canceled. `value` stays signed
    /// as written and the player is paid `max(value, 0)`; count is kept at least one.
    /// `delay` arrives as 2: the ticks before the player can take the next orb
    /// (`Player.takeXpDelay`) once this one is taken, 0 letting them take one every tick.
    /// Canceling leaves the orb and pickup delay unchanged. Server-side. Diverges from upstream: renamed from `experience_orb_pickup`, to NeoForge's `PlayerXpEvent.PickupXp`.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "canceled",
        neoforge = "PlayerXpEvent.PickupXp",
        cancellable = true
    )]
    fn pickup_xp(
        player: u128,
        dimension: &str,
        orb: u32,
        value: &mut i32,
        count: &mut u32,
        delay: &mut u32,
        canceled: &mut bool,
    );
}
