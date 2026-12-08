//! The `world_saving` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The server is about to save the whole world (Fabric's `ServerLifecycleEvents.BEFORE_SAVE`):
    /// the autosave, `/save-all`, a pause or the server stopping, before any level is written.
    /// `wait` says the chunk writes will be flushed before the save returns. `level_save` follows
    /// for each level, then `world_saved`. Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "none (NeoForge has no such event)",
        fabric = "ServerLifecycleEvents.BEFORE_SAVE"
    )]
    fn world_saving();
}
