//! The fog colour inside a mod's world fluid.
pub trait Hooks {
    /// NeoForge's `IClientFluidTypeExtensions.modifyFogColor`: asked each frame the camera is
    /// inside the world fluid `fluid` (its id, `mymod:brine`), of the `FluidPart`s attached to
    /// that fluid, as the world fog colour is computed. `color` is the RGB (0..=1 each) vanilla
    /// computed, with the fluid file's `fog` applied; set it to change it. It runs after
    /// `block_fog_color` and before the global `compute_fog_color` listeners. Only finite
    /// components in 0..=1 are kept. `camera_entity` is the network id of the entity the camera
    /// follows; `partial_tick` is the fraction of the tick elapsed. Nothing is asked while no
    /// part listens. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "fluid",
        key = "fluid",
        neoforge = "IClientFluidTypeExtensions.modifyFogColor"
    )]
    fn fluid_fog_color(fluid: &str, camera_entity: i32, partial_tick: f32, color: &mut [f32; 3]);
}
