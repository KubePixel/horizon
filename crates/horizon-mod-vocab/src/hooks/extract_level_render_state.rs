//! The `extract_level_render_state` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A mod stores its own data on the level's render state (NeoForge's
    /// `ExtractLevelRenderStateEvent`): once a frame, as the world is extracted and before any of
    /// it is drawn. `data` starts empty each frame; what a mod sets (`RenderData::set`) is read
    /// back while drawing by `BlockEntityDrawContext::level_render_data`, in the mob, entity
    /// renderer and entity layer draws of the same frame. Client-only, noncancellable; nothing is
    /// built when no mod listens.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "ExtractLevelRenderStateEvent",
        cancellable = false,
        fabric = ["LevelExtractionEvents.END_EXTRACTION", "LevelRenderEvents.END_EXTRACTION"],
    )]
    fn extract_level_render_state();
}
