//! The `bubble_column_direction` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Which way the block state this part is attached to starts a bubble column in the water
    /// above it (`IBlockExtension.getBubbleColumnDirection`): set `direction` to decide.
    /// `direction` starts with vanilla's answer, which the block tags
    /// `enables_bubble_column_push_up` (`Up`) and `enables_bubble_column_drag_down` (`Down`) give,
    /// `None` for a block in neither. The answer decides whether a column forms over the block
    /// (when the water above it is checked or ticks), which way it flows, and whether a column
    /// already standing on it survives, so a part answering `None` for a block in a tag stops the
    /// column and one answering `Up` or `Down` for a block in neither starts it. Asked on an
    /// authoritative server with the state of the block below the column and its `pos`: answer
    /// from them and level reads, without changing the world. With no part attached to the
    /// state, the cost is one table lookup. Diverges from upstream: the tags' answer is given.
    #[hook(
        side = "server",
        contract = "collect",
        out = "direction",
        scope = "block",
        key = "state",
        target = "horizon_client::game::native_hooks::bubble_column_direction::GameLevel<'_>::native_bubble_column_direction",
        neoforge = "IBlockExtension.getBubbleColumnDirection"
    )]
    fn bubble_column_direction();
}
