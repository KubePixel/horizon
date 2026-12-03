use super::*;

impl Game<'_> {
    /// `IBlockExtension.addLandingEffects`: whether the parts of `state`'s block drew the landing
    /// crumbs at `pos` themselves, so vanilla's are not drawn or sent. Server-side.
    pub(in crate::game) fn landing_effects_handled(
        &mut self,
        state: BlockStateId,
        pos: [i32; 3],
        count: i32,
        entity: Option<u32>,
    ) -> bool {
        let mut cancel = false;
        if crate::game::api_values::block_state::block_listens(
            mod_api::HookId::AddLandingEffects,
            state,
        ) {
            let entity = self.effect_living_ref(entity.map(|id| id as i32));
            self.native_add_landing_effects(super::fire::AddLandingEffectsCall {
                state,
                entity,
                pos: horizon_core::position::BlockPos::new(pos[0], pos[1], pos[2]),
                count,
                cancel: &mut cancel,
            });
        }
        cancel
    }

    #[inline(never)]
    pub(in crate::game) fn native_add_landing_effects(
        &mut self,
        call: super::fire::AddLandingEffectsCall<'_>,
    ) {
        self.fire_add_landing_effects(call);
    }
}
