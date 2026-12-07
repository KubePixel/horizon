//! The `client_connection_phase` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// This client's connection to a server reached `phase`
    /// (`ClientConnectionPhase`): the login starting or ending early, a
    /// configuration starting (after the login, or when the server sends the
    /// client back), finishing, or ending early. The play phase has
    /// `client_player_logging_in` and `client_player_logging_out`. Not told
    /// for an integrated world's own memory connection. Client-side.
    #[hook(side = "client", contract = "listen", cancellable = false, fabric = ["ClientConfigurationConnectionEvents.INIT", "ClientConfigurationConnectionEvents.START", "ClientConfigurationConnectionEvents.COMPLETE", "ClientConfigurationConnectionEvents.DISCONNECT", "ClientConfigurationConnectionEvents.READY", "ClientLoginConnectionEvents.INIT", "ClientLoginConnectionEvents.QUERY_START", "ClientLoginConnectionEvents.DISCONNECT"])]
    fn client_connection_phase();
}
