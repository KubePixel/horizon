use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `ChunkDataEvent.Load`: a chunk read from the save, with the mods' namespaced keys.
    /// Server-side.
    pub(in crate::game) fn native_chunk_data_load(
        &mut self,
        dimension: &str,
        chunk: [i32; 2],
        data: &horizon_core::nbt::Compound,
    ) {
        self.fire_chunk_data_load(dimension, chunk, data);
    }
}
