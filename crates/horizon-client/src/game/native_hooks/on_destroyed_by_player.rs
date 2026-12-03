use super::*;

impl Game<'_> {
    /// A player removes a block with `tool`, the held stack (`None` for a bare hand)
    /// (`IBlockExtension.onDestroyedByPlayer`): the block's parts may do the
    /// removal themselves, and say whether the block was destroyed. `destroyed`
    /// left `None` keeps vanilla's `playerWillDestroy` and removal.
    pub(in crate::game) fn native_on_destroyed_by_player(
        &mut self,
        call: super::fire::OnDestroyedByPlayerCall<'_>,
    ) {
        self.fire_on_destroyed_by_player(call);
    }
}
