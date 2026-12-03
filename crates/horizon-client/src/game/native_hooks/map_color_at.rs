use super::*;

impl Game<'_> {
    /// `IBlockExtension.getMapColor` at a position: the map color id of `state` at `pos`,
    /// `default_color` being the state's own. The host is read-only.
    #[inline(always)]
    pub(in crate::game) fn native_map_color_at(
        &self,
        pos: BlockPos,
        state: BlockStateId,
        default_color: u8,
        color: &mut Option<u8>,
    ) {
        self.fire_map_color_at(pos, state, default_color, color);
    }
}
