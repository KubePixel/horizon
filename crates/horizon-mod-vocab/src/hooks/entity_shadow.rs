//! The `entity_shadow` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// `EntityRenderDispatcher.renderShadow` for a mob's blob shadow: asked once a frame for each
    /// mob the frame draws that casts one (visible, not canceled by `render_living_pre`, with
    /// Entity Shadows on and no shader pack's own sun shadows replacing them), before the
    /// shadow's quads are built. `radius` is the shadow's radius in blocks (the type's, times
    /// its scale and age) and `opacity` its strength (1 at vanilla's; the shadow also fades with
    /// the distance from the camera). Change either, or set `cancel` to draw no shadow for this
    /// mob this frame (Player Animation Library does for the player's first-person body). The
    /// window's own player is not a mob of the level and is not asked.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "none (EntityRenderDispatcher.renderShadow fires no event)",
        cancellable = false
    )]
    fn entity_shadow();
}
