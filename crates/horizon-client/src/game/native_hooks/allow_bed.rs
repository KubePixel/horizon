use super::*;

impl Game<'_> {
    /// Whether the block `state` at `pos` is a bed for the player `entity`; `is_bed` arrives
    /// holding the game's answer. Read-only. Server-side.
    pub(in crate::game) fn native_allow_bed(
        &self,
        entity: LivingRef,
        pos: [i32; 3],
        state: BlockStateId,
        is_bed: &mut bool,
    ) {
        self.fire_allow_bed(entity, pos, state, is_bed);
    }
}
