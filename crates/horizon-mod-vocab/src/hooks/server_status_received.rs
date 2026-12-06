//! The `server_status_received` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A server answered a Multiplayer list ping (`ServerStatusPinger`'s `handleStatusResponse`):
    /// told on the game thread, the next frame the Multiplayer screen is drawn, for each answer
    /// that arrived since. `address` is the saved row's address (private player data: don't log or
    /// send it). `status` is the answer: description, version, protocol, players, ping and the
    /// status object's other fields in `extra` (the secure-chat flag, mod information). The same
    /// value reaches `server_list_row_decorations` as `status`. Only servers that answered with a
    /// status are told, not failed or pre-netty ones.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "none (ClientStatusPacketListener.handleStatusResponse fires no event)",
        cancellable = false
    )]
    fn server_status_received();
}
