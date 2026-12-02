use super::*;

impl Game<'_> {
    /// `IBlockExtension.addRunningEffects`: whether the parts of `state`'s block drew the sprint
    /// dust from the block at `pos` themselves, so vanilla's crumb is not drawn. Client-side.
    pub(in crate::game) fn running_effects_handled(
        &mut self,
        state: BlockStateId,
        pos: [i32; 3],
    ) -> bool {
        let mut cancel = false;
        if mod_api::__private::has_scoped_hook(mod_api::HookId::AddRunningEffects) {
            self.native_add_running_effects(super::fire::AddRunningEffectsCall {
                state,
                pos: horizon_core::position::BlockPos::new(pos[0], pos[1], pos[2]),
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
