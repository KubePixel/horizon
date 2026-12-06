//! The `entity_set_fire_ticks` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// `Entity.setRemainingFireTicks` for a player, a guest or a mob: the engine, or a mod's
    /// `entity_set_remaining_fire_ticks`, is about to give `entity` `requested` ticks of
    /// fire while it holds `current` (negative is the fire-immune countdown). Told only
    /// when the new value is higher than `current`: setting fire, not the burn counting
    /// down or `clear_fire`. Change `requested` to burn for another time, or set `cancel`
    /// to keep `current`, as Ars Nouveau's wet-entity check does. The scattered writes of a
    /// burning entity's own tick (the countdown, water and rain putting it out) are not
    /// told. Server-side.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        neoforge = "none (Mixins on Entity.setRemainingFireTicks)"
    )]
    fn entity_set_fire_ticks();
}
