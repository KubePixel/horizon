//! Client sprint dust.
pub trait Hooks {
    /// NeoForge's `IBlockExtension.addRunningEffects`: asked before a runner's sprint dust
    /// (`Entity.spawnSprintParticle`) is drawn from the block `state` at `pos` under its feet,
    /// for the window's own player and every client copy of a sprinting mob, each tick. Set
    /// `cancel` when the part drew its own effect through `ClientHost` and vanilla's crumb should
    /// not be drawn; otherwise vanilla draws it unless the block is invisible. The runner is not
    /// an argument.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "cancel",
        scope = "block",
        key = "state",
        neoforge = "IBlockExtension.addRunningEffects"
    )]
    fn add_running_effects(state: BlockState, pos: BlockPos, cancel: &mut bool);
}
