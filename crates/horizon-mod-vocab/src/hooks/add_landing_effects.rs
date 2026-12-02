//! Landing particles.
pub trait Hooks {
    /// NeoForge's `IBlockExtension.addLandingEffects`: asked before the block crumbs of a landing
    /// (`LivingEntity.checkFallDamage`'s `sendParticles`: a player, a mob or a vehicle landing
    /// hard enough) are drawn from the block `state` the entity landed on at `pos`, with the
    /// `count` vanilla would draw. Set `cancel` when the part drew its own through its host and
    /// vanilla's should not be drawn, here and for every player the game sends them to. The
    /// entity and the state below are not arguments.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        scope = "block",
        key = "state",
        neoforge = "IBlockExtension.addLandingEffects"
    )]
    fn add_landing_effects(state: BlockState, pos: BlockPos, count: i32, cancel: &mut bool);
}
