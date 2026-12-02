//! What a mod asks of the renderer's main target (`Hooks::configure_main_render_target`).

/// One capability a mod asks the main render target for, once at startup. The colour format,
/// samples, extent and the other attachments are the renderer's and are not offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub enum MainTargetRequest {
    /// A stencil aspect on the main depth attachment (NeoForge's
    /// `ConfigureMainRenderTargetEvent.enableStencil`), cleared to 0 each frame. Vanilla drawing
    /// leaves it untouched; a mod's pipelines declare stencil state with
    /// [`crate::RenderPipeline::with_stencil`] to read and write it.
    Stencil,
}
