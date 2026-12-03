//! The `client_falling_tick` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A client copy of a falling block of `state` ticked and is still in the air
    /// (`IFallableExtension.fallingTick` on the client). Heard once for each tick the window's
    /// own copy ends falling, between the server's updates, with the block `pos` it is in and
    /// its `position` and `velocity` after the move. Read-only: the server owns the falling
    /// block, a part that must change it does so in `falling_tick`. A part can draw through
    /// `ClientHost`. Only a state a part listens to costs more than one table lookup.
    /// Diverges from upstream: new hook.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "block",
        key = "state",
        neoforge = "IFallableExtension.fallingTick"
    )]
    fn client_falling_tick(
        state: BlockState,
        pos: BlockPos,
        position: [f64; 3],
        velocity: [f64; 3],
    );
}
