//! The `block_shape` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The outline and collision of the mod block `state` at `pos`, computed from its state and
    /// its neighbours (`BlockBehaviour.getShape` and `getCollisionShape` with a level and a
    /// position): a track that bends to the blocks beside it, a pipe that reaches its
    /// neighbours. Answer `Some(BlockShape { outline, collision })` to replace the shape the
    /// block declares for this one cell; `None` keeps the declared shape. Boxes are in block
    /// space and must lie inside the unit cube (a box outside it, a non-finite or inverted one
    /// refuses the answer with a warning and the declared shape stays). The block must declare a
    /// non-empty collision shape of its own: a state declared with none is skipped by every
    /// collision scan. Asked on both sides, where the game keeps each answer for its cell: when
    /// the block or any of its six neighbours changes, and when a chunk with such a block loads.
    /// So the answer may read the blocks around `pos` through the level, and nothing else that
    /// changes: it is not asked again until a neighbour changes. Entity movement, the selection
    /// outline and the level host's `block_shape` read it; a shape of a block another subsystem
    /// asks the table directly (boats' placement, falling-block landing, mob pathing) is the
    /// declared one. The level is read-only. With no part attached to the state, the cost is one
    /// table lookup. Diverges from upstream: new hook.
    #[hook(
        side = "both",
        contract = "replace",
        out = "shape",
        scope = "block",
        key = "state",
        target = "horizon_client::game::native_hooks::block_shape::GameLevel<'_>::native_block_shape",
        neoforge = "IBlockExtension (BlockBehaviour.getShape and getCollisionShape with a level)"
    )]
    fn block_shape();
}
