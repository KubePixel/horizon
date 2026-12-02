//! The `structure_block_attack` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A player swung at (left-clicked) a block a moving structure carries: their view ray, from
    /// their eyes within their block reach, met the block of `structure` in its local cell
    /// `local` on face `face` at `location` (world space), nearer than any world block. `player`
    /// is the player's UUID. Heard once a swing (`ServerboundSwingPacket`). The carried block is
    /// not dug by the game, and a world block behind it can't be dug while it is in the way: a
    /// mod decides what a hit does (breaks the cell, damages it, ignores it). Asked on the
    /// server, for every player (the server reads the ray itself, so a vanilla client works
    /// too). Diverges from upstream: new hook (Create's contraption interactions).
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "none (Create contraptions)",
        cancellable = false
    )]
    fn structure_block_attack();
}
