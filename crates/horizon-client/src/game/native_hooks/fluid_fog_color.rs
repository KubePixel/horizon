use super::*;

impl Game<'_> {
    /// `IClientFluidTypeExtensions.modifyFogColor`: the parts of the fluid the camera is inside
    /// may change the fog colour. Only finite components in 0..=1 are kept. Nothing is asked
    /// while no part listens.
    pub(in crate::game) fn fluid_fog_color(
        &self,
        partial: f32,
        camera: [f64; 3],
        rgb: &mut [f32; 3],
    ) {
        if !mod_api::__private::has_scoped_hook(mod_api::HookId::FluidFogColor) {
            return;
        }
        let pos = camera.map(|c| c.floor() as i32);
        let state = self.world.block(pos[0], pos[1], pos[2]);
        let mut color = *rgb;
        self.native_fluid_fog_color(mod_api::__private::FluidFogColorCall {
            fluid: &self.res.facts().get(state).name,
            camera_entity: self.own_entity_id(),
            partial_tick: partial,
            color: &mut color,
        });
        if color
            .iter()
            .all(|v| v.is_finite() && (0.0..=1.0).contains(v))
        {
            *rgb = color;
        }
    }

    pub(in crate::game) fn native_fluid_fog_color(&self, call: mod_api::__private::FluidFogColorCall<'_>) {
        self.fire_fluid_fog_color(call);
    }
}
