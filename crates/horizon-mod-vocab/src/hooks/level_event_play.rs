//! The `level_event_play` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// `ServerLevel.levelEvent(source, id, pos, data)`: the level in place is about to play
    /// level event `id` (`LevelEvent.PARTICLES_DESTROY_BLOCK` is 2001, a sound 1000s,
    /// particles 2000s) at `pos` with `data`, for its players. `source` is the player the
    /// event leaves out, if any. Change `pos` to play it elsewhere, or set `cancel` to drop
    /// it (Modular Routers' fake player's block-break effect). Told for every event the
    /// engine raises and for a mod's `level_level_event`, once, before any player is sent it.
    /// Not told for `global_level_event`. Server-side.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        neoforge = "none (Mixins on ServerLevel.levelEvent)"
    )]
    fn level_event_play();
}
