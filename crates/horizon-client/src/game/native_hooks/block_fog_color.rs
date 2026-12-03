use super::*;

impl Game<'_> {
    /// `IClientBlockExtensions.getFogColor`: the parts of the camera block's state may change the
    /// fog colour vanilla computed. Only finite components in 0..=1 are kept.
    pub(in crate::game) fn block_fog_color(
        &self,
        partial: f32,
        camera: [f64; 3],
        rgb: &mut [f32; 3],
    ) {
        let pos = camera.map(|c| c.floor() as i32);
        let state = self.world.block(pos[0], pos[1], pos[2]);
        if !crate::game::api_values::block_state::block_listens(
            mod_api::HookId::BlockFogColor,
            state,
        ) {
            return;
        }
        let mut color = *rgb;
        self.native_block_fog_color(super::fire::BlockFogColorCall {
            state,
            pos: horizon_core::position::BlockPos::new(pos[0], pos[1], pos[2]),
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

    pub(in crate::game) fn native_block_fog_color(&self, call: super::fire::BlockFogColorCall<'_>) {
        self.fire_block_fog_color(call);
    }
}
