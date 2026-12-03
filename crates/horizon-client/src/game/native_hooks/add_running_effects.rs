use super::*;

impl Game<'_> {
    /// `IBlockExtension.addRunningEffects`: whether the parts of `state`'s block drew the sprint
    /// dust from the block at `pos` themselves (`runner`: the mob's id, none for the window's player), so vanilla's crumb is not drawn. Client-side.
    pub(in crate::game) fn running_effects_handled(
        &mut self,
        state: BlockStateId,
        pos: [i32; 3],
        runner: Option<u32>,
    ) -> bool {
        let mut cancel = false;
        if crate::game::api_values::block_state::block_listens(
            mod_api::HookId::AddRunningEffects,
            state,
        ) {
            let entity = self.effect_living_ref(runner.map(|id| id as i32));
            self.native_add_running_effects(super::fire::AddRunningEffectsCall {
                state,
                pos: horizon_core::position::BlockPos::new(pos[0], pos[1], pos[2]),
                entity,
                cancel: &mut cancel,
            });
        }
        cancel
    }

    pub(in crate::game) fn native_add_running_effects(
        &mut self,
        call: super::fire::AddRunningEffectsCall<'_>,
    ) {
        self.fire_add_running_effects(call);
    }
}
