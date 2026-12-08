//! The `client_player_broke_block` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The window's own player broke the block `state` at `pos` in the client's level (Fabric's
    /// `ClientPlayerBlockBreakEvents.AFTER`, vanilla `MultiPlayerGameMode.destroyBlock` once its
    /// `setBlock` took): a remote server's predicted break, or a single-player break once the
    /// block is gone. Not told for a break the game refused (a game master block without the
    /// rights), nor for other players' breaks. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "none (NeoForge has no client after-break event)",
        fabric = "ClientPlayerBlockBreakEvents.AFTER"
    )]
    fn client_player_broke_block();
}
