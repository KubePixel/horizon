use super::*;
use mod_api::SpawnReason;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `SpawnClusterSizeEvent`: a pack's size limit for mob type `kind`. Server-side.
    pub(in crate::game) fn native_mob_spawn_cluster_size(
        &self,
        dimension: &str,
        kind: &str,
        reason: SpawnReason,
        size: &mut u32,
    ) {
        self.fire_mob_spawn_cluster_size(dimension, kind, reason, size);
    }
}
