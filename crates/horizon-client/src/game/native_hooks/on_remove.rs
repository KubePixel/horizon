use super::*;

impl GameLevel<'_> {
    /// `Block.onRemove`: the block `state` at `pos` was replaced by `new_state` (`moved`: by a
    /// piston) before the neighbours were told. `ticks` is the write's. `removed` is the mod
    /// block entity the write took from `pos`, if it had one.
    #[inline(always)]
    pub(in crate::game) fn native_on_remove(
        &mut self,
        ticks: &mut Ticks,
        call: super::fire::OnRemoveCall<'_>,
    ) {
        self.fire_on_remove(ticks, call);
    }
}
