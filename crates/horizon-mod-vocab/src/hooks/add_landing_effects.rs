//! Landing particles.
pub trait Hooks {
    /// NeoForge's `IBlockExtension.addLandingEffects`: asked before the block crumbs of a landing
    /// (`LivingEntity.checkFallDamage`'s `sendParticles`: a player, a mob or a vehicle landing
    /// hard enough) are drawn from the block `state` the entity landed on at `pos`, with the
    /// `count` vanilla would draw. Set `cancel` when the part drew its own through its host and
    /// vanilla's should not be drawn, here and for every player the game sends them to. The
    /// `entity` is the one that landed (a player, a mob, a sniffer digging; none when the game
    /// cannot name it). The state below is not an argument.
    #[hook(
        side = "server",
        contract = "cancel",
        version = 2,
        out = "cancel",
        scope = "block",
        key = "state",
        neoforge = "IBlockExtension.addLandingEffects"
    )]
    fn add_landing_effects(state: BlockState, pos: BlockPos, count: i32, entity: Option<LivingRef>, cancel: &mut bool);
}
