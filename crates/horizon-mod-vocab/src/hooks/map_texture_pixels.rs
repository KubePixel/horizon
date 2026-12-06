//! The `map_texture_pixels` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Before a map's 128 by 128 texture is uploaded (`MapRenderer.MapInstance.updateTexture`,
    /// after the pixels are filled from the map's colours): once each time the map's colours
    /// changed, or it joined the screen. `id` is the map id, `colors` the map's 16384 colour
    /// bytes (`MapItemSavedData.colors`: base colour id times 4 plus shade, row by row), and
    /// `rgba` the 16384 pixels the game worked out from them as `0xAARRGGBB` (0 for no colour).
    /// A mod rewrites `rgba` to tint or light the map (Supplementaries); what is left is
    /// uploaded. The edit lasts until the colours change again.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "none (MapRenderer.MapInstance.updateTexture fires no event)",
        cancellable = false
    )]
    fn map_texture_pixels();
}
