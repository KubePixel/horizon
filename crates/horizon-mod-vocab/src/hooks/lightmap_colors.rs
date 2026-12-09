//! The `lightmap_colors` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The lightmap was just built (vanilla's `LightTexture.updateLightTexture`, in 26.3
    /// `Lightmap.render`, which Fabric mods such as Polytone and Wakes patch with Mixin): `pixels`
    /// is the 16 by 16 texture the world, entities and items are lit with, RGBA bytes in rows of
    /// sky light level (0 to 15) by columns of block light level, so the texel of sky level `s` and
    /// block level `b` starts at `(s * 16 + b) * 4`. `sky_factor` is the frame's sky light factor
    /// (the dimension's `visual/sky_light_factor` attribute, lower at night), `block_factor` the
    /// block light's (1.4 plus the torch flicker). Change the bytes to recolour the light; the edit
    /// is drawn this frame and the F3 lightmap view shows it. Asked once a frame while a mod
    /// listens. Not asked while the Full Bright option is on, nor while a resource pack's
    /// `core/lightmap` shader draws the lightmap on the GPU. It runs inside the renderer with no
    /// `Host`. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        target = "horizon_client_render::gfx::core_lightmap::native_lightmap_colors",
        neoforge = "none (vanilla LightTexture.updateLightTexture; NeoForge adds no event for it)"
    )]
    fn lightmap_colors();
}
