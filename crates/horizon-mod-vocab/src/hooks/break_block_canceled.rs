//! The `break_block_canceled` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A player's break of the block `state` at `pos` was canceled by a `break_block` listener
    /// (Fabric's `PlayerBlockBreakEvents.CANCELED`): told to every mod, the canceling one
    /// included, after the block was kept and before the guest sees it back. The helpers read
    /// the breaking player as the acting one. Not told for a break the game itself refused
    /// (spawn protection, a tool that cannot break blocks, a game master block). Server-side.
    #[hook(side = "server", contract = "listen", cancellable = false, fabric = "PlayerBlockBreakEvents.CANCELED")]
    fn break_block_canceled();
}
