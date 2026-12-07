//! Client startup completion hook.

pub trait Hooks {
    /// The client has fully started, once per game process on the render thread: after
    /// `client_setup` and the client configs' load, before the first screen, connection or
    /// tick. NeoForge's `ClientStartedEvent`. Not for a dedicated server or a splitscreen guest.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "ClientStartedEvent",
        cancellable = false,
        fabric = "ClientLifecycleEvents.CLIENT_STARTED",
    )]
    fn client_started();
}
