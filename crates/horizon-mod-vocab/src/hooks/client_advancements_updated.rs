//! The `client_advancements_updated` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The client's advancements changed (`ClientAdvancements.update`, at RETURN): the server
    /// sent a `ClientboundUpdateAdvancements`, or in single player an advancement's progress
    /// changed. `added` are the advancements new to the client, `progressed` the ones whose
    /// criteria were sent (new or changed progress), `removed` the ones taken away. The
    /// state `ClientHost::advancement_progress` answers is already updated. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "none (ClientAdvancements.update fires no event; AdvancementEvent is server side)",
        cancellable = false
    )]
    fn client_advancements_updated();
}
