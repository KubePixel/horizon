//! The `end_spikes` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The obsidian pillars of the main End island are being decided
    /// (`SpikeFeature.getSpikesForLevel`, which the End spike feature, the dragon fight's
    /// crystals and the respawn ritual all ask, and which YUNG's Better End Island replaces with
    /// its own island). `seed` is the level's world seed, the only level identity a worker has;
    /// `spikes` starts with vanilla's ten (a seeded shuffle of ten sizes around a circle of
    /// radius 42) and a listener may replace, add to or remove from it: every asker then sees the
    /// same pillars, so the feature, the crystals' places and the dragon's healing beams agree.
    /// Pillars the feature places keep vanilla's blocks; a mod that draws them itself listens to
    /// `place_end_spike`. The answer must be a pure function of the arguments: it runs on the
    /// worldgen worker threads and on the server thread, and the game asks again whenever a
    /// chunk generates or the dragon fight starts. With no listener the game pays one
    /// subscription check. With the server's worldgen `context`: no `Host`, no writes.
    #[hook(
        side = "server",
        contract = "listen",
        context = "worldgen",
        target = "mod_api::world::feature_rules::native_end_spikes",
        neoforge = "none (a Mixin target in NeoForge: SpikeFeature.getSpikesForLevel)"
    )]
    fn end_spikes();
}
