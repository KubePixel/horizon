use super::*;

impl HitLevel<'_> {
    /// `IEntityExtension.getBlockBounciness`: entity `entity` of type `kind` lands on `state` at
    /// `pos`; `factor` is the block's restitution after its parts, which the entity type's parts
    /// may change. Asked on both sides, in the level of the side that ticks the entity.
    pub(in crate::game) fn native_block_bounciness(
        &self,
        entity: i32,
        kind: &str,
        state: BlockStateId,
        pos: BlockPos,
        factor: &mut f32,
    ) {
        self.fire_block_bounciness(entity, kind, state, pos, factor);
    }
}

/// Whether a part of the entity type `kind` answers `block_bounciness`.
pub(in crate::game) fn bounciness_listens(kind: &str) -> bool {
    let hook = mod_api::HookId::BlockBounciness;
    mod_api::__private::has_part_hook(hook)
        && mod_api::__private::entity_part_hooked(hook, "block_bounciness", kind)
}
