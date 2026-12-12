//! The `fishing_line` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A fishing hook's line is about to be drawn (vanilla's `FishingHookRenderer.submit`, from the
    /// ends its `extractRenderState` computes), once a frame for each line: this player's own hook
    /// and every other player's the client sees. `hook_entity` is the hook's entity id,
    /// `owner_is_local` whether this window's player cast it, and `partial_tick` the frame's part of
    /// a tick. `hook_end` is the line's end at the hook, a quarter block above its interpolated
    /// position, and `hand_end` its end at the rod in the owner's hand (`getPlayerHandPos`: on the
    /// camera's near plane in first person, beside the body otherwise), both in level coordinates
    /// for this frame: vanilla draws 16 black segments between them, sagging as `y * (a² + a) / 2`.
    /// Cancel (return `Flow::Cancel`) and the line is not drawn, so a mod can draw its own between
    /// the same ends (`submit_custom_geometry`); set `hide_bobber` and the hook's bobber is not
    /// drawn this frame either. Client-side.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "cancel",
        neoforge = "none (vanilla FishingHookRenderer.submit; NeoForge adds no event for it)"
    )]
    fn fishing_line(
        hook_entity: u32,
        owner_is_local: bool,
        hook_end: [f64; 3],
        hand_end: [f64; 3],
        partial_tick: f32,
        hide_bobber: &mut bool,
        cancel: &mut bool,
    );
}
