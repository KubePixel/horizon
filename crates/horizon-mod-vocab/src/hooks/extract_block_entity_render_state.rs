//! The `extract_block_entity_render_state` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A mod stores its own data on a block entity's render state (Fabric's
    /// `FabricRenderState.setData` on `BlockEntityRenderState`): once a frame for each mod block
    /// entity at `pos` (block `block`, state `state`, data `entity`), right before its
    /// `block_entity_submit` draws it. `data` starts empty each time; what a mod sets
    /// (`RenderData::set`) is read back by that draw through `BlockEntityDrawContext::render_data`.
    /// A block entity drawn from kept geometry (`BlockEntityDrawContext::keep`) is not submitted,
    /// so it is not asked. Client-only, noncancellable; nothing is built when no mod listens.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "none (NeoForge's render state modifiers are for entities only)",
        cancellable = false
    )]
    fn extract_block_entity_render_state();
}
