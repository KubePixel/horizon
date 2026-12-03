use super::*;

impl Game<'_> {
    /// The positional overlay answer (`overlay` starts with the per-state answer); asked at the
    /// tick-end pass of the model data store. Client-side.
    pub(in crate::game) fn native_should_display_fluid_overlay_at(
        &self,
        state: BlockStateId,
        pos: BlockPos,
        fluid: mod_api::FluidState,
        overlay: &mut bool,
    ) {
        self.fire_should_display_fluid_overlay_at(state, pos, fluid, overlay);
    }
}
