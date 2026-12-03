use super::*;

impl Game<'_> {
    /// The positional hidden-face answer (`hidden` starts with the per-state answer); asked at the
    /// tick-end pass of the model data store. Client-side.
    pub(in crate::game) fn native_should_hide_adjacent_fluid_face_at(
        &self,
        state: BlockStateId,
        pos: BlockPos,
        direction: Direction,
        fluid: mod_api::FluidState,
        hidden: &mut bool,
    ) {
        self.fire_should_hide_adjacent_fluid_face_at(state, pos, direction, fluid, hidden);
    }
}
