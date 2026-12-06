use super::*;

impl Game<'_> {
    /// `MapRenderer.MapInstance.updateTexture`: map `id`'s `colors` and its pixels `rgba`
    /// (ARGB) before the upload, which a mod may rewrite. Client-side.
    #[allow(clippy::ptr_arg)] // the hook's event carries the pixels as a mutable Vec
    pub(in crate::game) fn native_map_texture_pixels(
        &self,
        id: i32,
        colors: &[u8],
        rgba: &mut Vec<u32>,
    ) {
        self.fire_map_texture_pixels(id, colors, rgba);
    }
}
