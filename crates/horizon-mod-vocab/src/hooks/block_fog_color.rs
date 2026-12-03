//! The fog colour inside a block.
pub trait Hooks {
    /// NeoForge's `IClientBlockExtensions.getFogColor`: asked each frame the camera's own block
    /// (the block at the camera, `pos`) is the block `state`, for the parts attached to that
    /// block, as the world fog colour is computed. `color` is the RGB (0..=1 each) vanilla
    /// computed, before the global `compute_fog_color` listeners; set it to change it. Only
    /// finite components in 0..=1 are kept. `camera_entity` is the network id of the entity the
    /// camera follows; `partial_tick` is the fraction of the tick elapsed. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "block",
        key = "state",
        neoforge = "IClientBlockExtensions.getFogColor"
    )]
    fn block_fog_color(
        state: BlockState,
        pos: BlockPos,
        camera_entity: i32,
        partial_tick: f32,
        color: &mut [f32; 3],
    );
}
