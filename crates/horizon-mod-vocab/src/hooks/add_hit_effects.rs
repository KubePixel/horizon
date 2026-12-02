//! Client block hit and destroy particles.
pub trait Hooks {
    /// Asked before the crumb particle a block shows on the face being mined (vanilla's one per
    /// mining tick, `ClientLevel.addBreakingParticles`). Spawn the block's own particles through
    /// the client host (`add_particle`) and set `cancel` to keep vanilla's crumb out; otherwise
    /// vanilla's crumb of the block's particle sprite shows. Not asked while the player hides
    /// block particles.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "cancel",
        scope = "block",
        key = "state",
        neoforge = "IClientBlockExtensions.addHitEffects"
    )]
    fn add_hit_effects(state: BlockState, pos: BlockPos, face: Direction, cancel: &mut bool);
    /// Asked before the burst of particles a broken block leaves (`ClientLevel.addDestroyBlockEffect`:
    /// the player's break, another player's, a brush finishing, the level event). Spawn the
    /// block's own particles through the client host (`add_particle`) and set `cancel` to keep
    /// vanilla's burst out; otherwise vanilla's burst of the block's particle sprite shows over
    /// its outline boxes. Not asked while the player hides block particles.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "cancel",
        scope = "block",
        key = "state",
        neoforge = "IClientBlockExtensions.addDestroyEffects"
    )]
    fn add_destroy_effects(state: BlockState, pos: BlockPos, cancel: &mut bool);
}
