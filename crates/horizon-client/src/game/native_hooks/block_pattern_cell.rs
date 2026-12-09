use super::*;

impl Game<'_> {
    /// One cell of the block pattern `pattern` (`base` for its base pattern) is matched: key
    /// `key` against `state` at `pos`. `matches` arrives holding vanilla's answer. Read-only.
    /// Server-side.
    pub(in crate::game) fn native_block_pattern_cell(
        &self,
        pattern: &str,
        base: bool,
        key: char,
        pos: [i32; 3],
        state: BlockStateId,
        matches: &mut bool,
    ) {
        self.fire_block_pattern_cell(pattern, base, key, pos, state, matches);
    }
}
