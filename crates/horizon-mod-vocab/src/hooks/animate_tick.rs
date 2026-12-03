//! The `animate_tick` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// `Block.animateTick`: the client's random display tick reached the block `state` at `pos`.
    /// `ClientLevel.animateTick` picks 667 positions within 15 blocks and 667 within 31 of the
    /// player's block `player` (when the window's own level is shown) every tick, runs the picked
    /// block's own display effects and then asks the parts of its state here, once per pick. A
    /// part draws through `ClientHost` (`add_particle`, local sounds). It reads no random of the
    /// game's: use the mod's own. Not heard inside a mod screen's scene, on a server, or where the
    /// picked column is not loaded. A state no part listens to costs one table lookup per pick.
    /// Diverges from upstream: new hook, a notice with no level argument.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "block",
        key = "state",
        neoforge = "Block.animateTick"
    )]
    fn animate_tick(state: BlockState, pos: BlockPos, player: BlockPos);
}
