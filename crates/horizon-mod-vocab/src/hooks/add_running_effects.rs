//! Client sprint dust.
pub trait Hooks {
    /// NeoForge's `IBlockExtension.addRunningEffects`: asked before a runner's sprint dust
    /// (`Entity.spawnSprintParticle`) is drawn from the block `state` at `pos` under its feet,
    /// for the window's own player and every client copy of a sprinting mob, each tick. Set
    /// `cancel` when the part drew its own effect through `ClientHost` and vanilla's crumb should
    /// not be drawn; otherwise vanilla draws it unless the block is invisible. `entity` is the runner.
    #[hook(
        side = "client",
        contract = "cancel",
        version = 2,
        out = "cancel",
        scope = "block",
        key = "state",
        neoforge = "IBlockExtension.addRunningEffects"
    )]
    fn add_running_effects(state: BlockState, pos: BlockPos, entity: Option<LivingRef>, cancel: &mut bool);
}
