use super::*;
use horizon_world::level::BubbleColumnDirection as Direction;
use mod_api::BubbleColumnDirection as Answer;

impl GameLevel<'_> {
    /// `IBlockExtension.getBubbleColumnDirection`: `direction` starts with the tags' answer and
    /// the parts of `state` at `pos` (the block below the column) may change it.
    #[inline(always)]
    pub(in crate::game) fn native_bubble_column_direction(
        &self,
        dimension: LevelDimension,
        pos: BlockPos,
        state: BlockStateId,
        direction: &mut mod_api::BubbleColumnDirection,
    ) {
        self.fire_bubble_column_direction(dimension, pos, state, direction);
    }

    /// `LevelAccess::adjust_bubble_column_direction`: the parts of `state` at `pos` answer on an
    /// authoritative server, and `vanilla` stands elsewhere.
    pub(in crate::game) fn part_bubble_column_direction(
        &self,
        pos: BlockPos,
        state: BlockStateId,
        vanilla: Direction,
    ) -> Direction {
        if !self.native_authoritative {
            return vanilla;
        }
        let mut answer = match vanilla {
            Direction::None => Answer::None,
            Direction::Up => Answer::Up,
            Direction::Down => Answer::Down,
        };
        self.native_bubble_column_direction(self.dimension, pos, state, &mut answer);
        match answer {
            Answer::Up => Direction::Up,
            Answer::Down => Direction::Down,
            _ => Direction::None,
        }
    }
}
