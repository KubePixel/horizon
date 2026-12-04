//! The final fog inside a mod's world fluid.
pub trait Hooks {
    /// NeoForge's `IClientFluidTypeExtensions.modifyFogRender`: asked each frame the camera is
    /// inside the world fluid `fluid` (its id), of the `FluidPart`s attached to that fluid, on
    /// the final fog, after the global `compute_fog_color` listeners and before the global
    /// `render_fog` ones. Change its colour and distances; an invalid colour or distance keeps
    /// the whole fog as it was. Nothing is asked while no part listens. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "fluid",
        key = "fluid",
        neoforge = "IClientFluidTypeExtensions.modifyFogRender"
    )]
    fn fluid_render_fog();
}
