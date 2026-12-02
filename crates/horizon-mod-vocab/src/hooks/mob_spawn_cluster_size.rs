//! The `mob_spawn_cluster_size` hook: declaration the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `SpawnClusterSizeEvent`: natural spawning asks how many mobs of type `kind` may
    /// spawn together in one pack (`Mob.getMaxSpawnClusterSize`), for any type, vanilla's
    /// included. `size` starts as the type's answer: its entity part's
    /// (`EntityPart::spawn_cluster_size`) when one answers, else vanilla's. Change it to change
    /// the pack limit. Listeners run in spawn passes that hold the level shared, on replayed
    /// ticks: keep them pure functions of their inputs. Server-side. Tick-time effect: one
    /// `listened` branch per spawned pack member with no listeners.
    #[hook(
        side = "server",
        contract = "listen",
        host = "read",
        neoforge = "SpawnClusterSizeEvent",
        cancellable = false
    )]
    fn mob_spawn_cluster_size();
}
