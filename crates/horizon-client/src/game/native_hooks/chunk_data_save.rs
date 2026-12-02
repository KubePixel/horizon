use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `ChunkDataEvent.Save`: a chunk about to be written, with the mods' namespaced keys to
    /// edit. Server-side.
    pub(in crate::game) fn native_chunk_data_save(
        &mut self,
        dimension: &str,
        chunk: [i32; 2],
        data: &mut horizon_core::nbt::Compound,
    ) {
        self.fire_chunk_data_save(dimension, chunk, data);
    }

    /// The mods' keys of a chunk's saved root: the namespaced ones (`mymod:pipes`). The chunk's
    /// own keys never have a namespace.
    pub(in crate::game) fn mod_chunk_keys(
        root: &horizon_core::nbt::Compound,
    ) -> horizon_core::nbt::Compound {
        root.iter()
            .filter(|(key, _)| Self::namespaced(key))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect()
    }

    /// Whether a chunk root key has a namespace (`mymod:pipes`), as a mod's keys do.
    pub(in crate::game) fn namespaced(key: &horizon_core::nbt::JavaString) -> bool {
        key.0.contains(&u16::from(b':'))
    }
}
