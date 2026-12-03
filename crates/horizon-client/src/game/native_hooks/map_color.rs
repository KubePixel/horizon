use super::*;

impl Game<'_> {
    /// `IBlockExtension.getMapColor` for an answer that depends only on the state: the map
    /// color id of `state`, `default_color` being its own. Pure, with no game receiver or host.
    pub(in crate::game) fn native_map_color(
        state: BlockStateId,
        default_color: u8,
        color: &mut Option<u8>,
    ) {
        Self::fire_map_color(state, default_color, color);
    }

    /// The map color id the map scan reads for `state` at `pos`, `base` being the state's own:
    /// the block's positional part first, then its per-state part (asked once a state in
    /// `per_state`), refused above 61. One table lookup for a block with neither part.
    pub(in crate::game) fn part_map_color(
        &self,
        pos: BlockPos,
        state: BlockStateId,
        base: u8,
        per_state: &mut std::collections::HashMap<BlockStateId, u8>,
    ) -> u8 {
        use crate::game::api_values::block_state::block_listens;
        use mod_api::HookId;
        if !self.is_logical_server() {
            return base;
        }
        let (at_pos, by_state) = (
            block_listens(HookId::MapColorAt, state),
            block_listens(HookId::MapColor, state),
        );
        if at_pos {
            let mut answer = None;
            if let Err(error) = horizon_client::crash::contain(|| {
                self.native_map_color_at(pos, state, base, &mut answer);
            }) {
                log::warn!("map_color_at callback failed: {error}");
            }
            if let Some(color) = answer.filter(|c| *c <= 61) {
                return color;
            }
        }
        if by_state {
            return *per_state.entry(state).or_insert_with(|| {
                let mut answer = None;
                Self::native_map_color(state, base, &mut answer);
                answer.filter(|c| *c <= 61).unwrap_or(base)
            });
        }
        base
    }
}
