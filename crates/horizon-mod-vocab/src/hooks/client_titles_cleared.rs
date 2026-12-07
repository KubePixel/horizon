//! The `client_titles_cleared` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The server cleared this client's title and subtitle
    /// (`ClientPacketListener.handleTitlesClear`; Fabric's
    /// `ClientReceiveMessageEvents.CLEAR_TITLES`), after they are gone.
    /// `reset` is set when the fade times went back to their defaults too.
    /// Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        cancellable = false,
        fabric = "ClientReceiveMessageEvents.CLEAR_TITLES"
    )]
    fn client_titles_cleared();
}
