//! The `player_connection_ended` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A client that sent its login left before play: `configuration` is
    /// false when it ended during the login (a refusal, a failed
    /// authentication, the client leaving), true when it ended during the
    /// configuration (Fabric's `ServerLoginConnectionEvents.DISCONNECT` and
    /// `ServerConfigurationConnectionEvents.DISCONNECT`). `name` is the
    /// player's, as authenticated when the login got that far. A player that
    /// reached play leaves through `player_logged_out` instead. It runs on the
    /// connection thread with no host. Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        cancellable = false,
        target = "horizon_client_lib::lan::conn::native_player_connection_ended",
        fabric = ["ServerConfigurationConnectionEvents.DISCONNECT", "ServerLoginConnectionEvents.DISCONNECT"],
    )]
    fn player_connection_ended();
}
