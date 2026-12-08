//! The `chunk_full_status_changed` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// `chunk`'s `FullChunkStatus` went from `old` to `new` (Fabric's
    /// `ServerChunkEvents.FULL_CHUNK_STATUS_CHANGE`): the status its ticket level gives
    /// (`ChunkTicketLevel::full_status`) changed. Told with `chunk_ticket_level_updated`,
    /// right after it, only for the level changes that cross a status, never with
    /// `old == new`; the same order, timing and limits apply. Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "none (NeoForge has no such event; ChunkTicketLevelUpdatedEvent carries the level)",
        fabric = "ServerChunkEvents.FULL_CHUNK_STATUS_CHANGE"
    )]
    fn chunk_full_status_changed();
}
