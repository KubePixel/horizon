//! The `player_pose` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The pose a player takes at the end of its tick (`Player.updatePlayerPose`): `vanilla` is
    /// the pose vanilla chose for player `entity` (standing, crouching, swimming, gliding,
    /// spinning or sleeping, after its fit checks). Set `pose` to `Some` to put the player in that
    /// pose instead, e.g. `Pose::Swimming` to crawl on demand; the box and the eyes follow it. The
    /// game takes the answer as it is, without a fit check, also for a passenger (a rider keeps a
    /// swimming answer; vanilla gives a rider its desired pose, which sits it up). It runs on the server for every
    /// player and on the window's own client for its prediction, on replayed ticks too, with the
    /// loop `context` of the side that ticks the player: register the mod on both and answer the
    /// same on both, or the server pulls the predicted player back. Neither NeoForge nor Fabric
    /// has an event here; Fabric mods (Balm's pose events, crawl mods) mixin into
    /// `Player.updatePlayerPose`.
    #[hook(
        side = "both",
        contract = "replace",
        out = "pose",
        context = "loop",
        neoforge = "none (vanilla Player.updatePlayerPose)",
        target = "horizon_client_lib::pose::native_player_pose"
    )]
    fn player_pose();
}
