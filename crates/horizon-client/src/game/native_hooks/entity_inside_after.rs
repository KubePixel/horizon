use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// An entity's block sweep crossed a block with a part for it; told once the entity's
    /// batch has ticked, with a `&mut dyn ServerHost`, so the part's writes are not lost to
    /// the entity's own tick.
    pub(in crate::game) fn native_entity_inside_after(
        &mut self,
        state: BlockStateId,
        pos: BlockPos,
        entity: EntityRef,
        precise: bool,
    ) {
        self.fire_entity_inside_after(state, pos, entity, precise);
    }
}
