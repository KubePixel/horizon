//! The `block_particle_sprite` hook: declarations the mod API generator reads (see `hooks/mod.rs`).
pub trait Hooks {
    /// The sprite the block `state` at `pos` breaks into (Fabric's
    /// `FabricBlockStateModel.particleMaterial(level, pos, state)` and
    /// `BlockStateModelSet.getParticleMaterial`): asked for the parts attached
    /// to that block whenever its terrain particles are made (breaking,
    /// mining crumbs, landing, running, brushing). `sprite` starts as the
    /// state's model particle texture (`minecraft:block/stone`); set it to a
    /// block atlas sprite to draw that one instead, so a facade or a cover
    /// breaks into what it shows. An empty name keeps the model's. The tint
    /// stays the block's. Client-side.
    #[hook(side = "client", contract = "listen", scope = "block", key = "state")]
    fn block_particle_sprite(state: BlockState, pos: BlockPos, sprite: &mut String);
}
