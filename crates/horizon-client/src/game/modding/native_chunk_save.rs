//! Full-chunk save seam. Event dispatch will be added separately.
use super::Game;
use horizon_client::chunk::Chunk;
use horizon_client::streaming::{ProtoSave, ProtoSnapshot};
use std::sync::Arc;

impl Game<'_> {
    /// Dispatch on the server thread with the exact full-chunk save copies.
    pub(super) fn native_full_chunk_snapshots(&mut self, chunks: &mut [Arc<Chunk>]) {
        if self.remote.is_some() || mod_api::__private::mods().is_empty() {
            return;
        }
        if mod_api::__private::listened(mod_api::HookId::ChunkDataSave) {
            for chunk in chunks.iter_mut() {
                // The save copies are fresh: each Arc is unique here.
                if let Some(chunk) = Arc::get_mut(chunk) {
                    self.chunk_data_save(chunk);
                }
            }
        }
        for chunk in chunks.iter() {
            self.native_full_chunk_snapshot(chunk);
        }
    }

    pub(super) fn native_late_full_chunk_snapshot(&mut self, chunk: &Chunk) {
        if self.remote.is_none() && !mod_api::__private::mods().is_empty() {
            self.native_full_chunk_snapshot(chunk);
        }
    }

    fn native_full_chunk_snapshot(&mut self, _chunk: &Chunk) {}

    /// `ChunkDataEvent.Save`: the mods edit the namespaced keys of the chunk's save copy; what
    /// they leave is what it keeps. A key without a namespace is dropped with a warning.
    fn chunk_data_save(&mut self, chunk: &mut Chunk) {
        let extras = Arc::make_mut(chunk.saved.get_or_insert_with(Default::default));
        let mut data = Self::mod_chunk_keys(&extras.root);
        let dimension = self.dim.id();
        self.native_chunk_data_save(dimension, [chunk.x, chunk.z], &mut data);
        let extras = Arc::make_mut(chunk.saved.get_or_insert_with(Default::default));
        extras.root.retain(|key, _| !Self::namespaced(key));
        for (key, value) in data {
            if Self::namespaced(&key) {
                extras.root.insert(key, value);
            } else {
                log::warn!(
                    "Horizon: a mod's chunk data key {} has no namespace and was not saved",
                    key.to_string_lossy()
                );
            }
        }
    }

    /// The proto stays checked out until all callbacks return and the save is submitted.
    pub(super) fn native_proto_snapshots(&mut self, protos: &[ProtoSave]) {
        if self.remote.is_some() || mod_api::__private::mods().is_empty() {
            return;
        }
        let access = self.streaming.proto_access();
        let dimension = self.dim.id();
        for save in protos {
            let Some(status) = access.status(&save.proto) else {
                continue;
            };
            self.native_proto_snapshot(ProtoSnapshot {
                dimension,
                pos: [save.pos.0, save.pos.1],
                proto: &save.proto,
                access: access.as_ref(),
                status,
            });
        }
    }

    fn native_proto_snapshot(&mut self, _snapshot: ProtoSnapshot<'_>) {}
}
