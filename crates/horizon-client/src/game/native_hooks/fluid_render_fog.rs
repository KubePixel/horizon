use super::*;

impl Game<'_> {
    /// `IClientFluidTypeExtensions.modifyFogRender`: the parts of the fluid the camera is inside
    /// may change the final fog, before the global `render_fog` listeners. The caller keeps the
    /// original fog when the answer is invalid. Nothing is asked while no part listens.
    pub(in crate::game) fn fluid_render_fog(
        &self,
        partial: f32,
        camera: [f64; 3],
        fog: &mut mod_api::client::fog::FogData,
    ) {
        if !mod_api::__private::has_scoped_hook(mod_api::HookId::FluidRenderFog) {
            return;
        }
        let pos = camera.map(|c| c.floor() as i32);
        let state = self.world.block(pos[0], pos[1], pos[2]);
        self.native_fluid_render_fog(&self.res.facts().get(state).name, partial, fog);
    }

    pub(in crate::game) fn native_fluid_render_fog(
        &self,
        fluid: &str,
        partial: f32,
        fog: &mut mod_api::client::fog::FogData,
    ) {
        self.fire_fluid_render_fog(fluid, partial, fog);
    }
}
