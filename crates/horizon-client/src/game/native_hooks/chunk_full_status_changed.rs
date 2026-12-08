use super::*;

/// The hook point. It does nothing in Horizon.
impl Game<'_> {
    /// `chunk`'s full status went from `old` to `new` (Fabric's
    /// `ServerChunkEvents.FULL_CHUNK_STATUS_CHANGE`). Server-side.
    pub(in crate::game) fn native_chunk_full_status_changed(
        &mut self,
        chunk: ChunkRef,
        old: mod_api::FullChunkStatus,
        new: mod_api::FullChunkStatus,
    ) {
        self.fire_chunk_full_status_changed(chunk, old, new);
    }
}
