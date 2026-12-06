//! The `client_connecting` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Before this client connects to a server (`ConnectScreen.startConnecting`, at HEAD):
    /// from the Multiplayer screen's Join, Direct Connection, a LAN game, a realm, a transfer
    /// packet, `--quickPlayMultiplayer` and a mod's own join. `address` is the address as typed
    /// or saved (`host:port`), `name` the server's name in the list, and `quick_play` whether
    /// the join came from quick play. Nothing is sent yet and no socket is open, so a mod can
    /// reset what it keeps per connection. Return `Flow::Cancel` to stop the attempt: the
    /// player stays on the screen they were on. Single-player worlds and the integrated server
    /// do not connect through here. Treat the address as private player data.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "canceled",
        neoforge = "none (ConnectScreen.startConnecting fires no event)",
        cancellable = true
    )]
    fn client_connecting();
}
