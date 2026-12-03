//! The `map_color` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The map color a block state shows on a map (`IBlockExtension.getMapColor`, `IBlockStateExtension.getMapColor`),
    /// when the answer depends only on the state: the id of a vanilla `MapColor` (0 to 61, 0 is
    /// transparent and the map looks through it to the block below). `default_color` is the state's
    /// own. Answer `Some(id)` to replace it, `None` to keep it. The game asks once per state
    /// and map update and reuses the answer for every position, so keep it a pure function of the state;
    /// a color above 61 is refused. A block whose color depends on its position implements `map_color_at`
    /// instead, which is asked first at each position. Asked while the host builds a map's colors, with the
    /// scan's hot path untouched when no mod block is met. With no part attached to the state, the cost is
    /// one table lookup. Diverges from upstream: new hook, split by whether the answer needs a position.
    #[hook(
        side = "both",
        contract = "replace",
        out = "color",
        scope = "block",
        key = "state",
        neoforge = "IBlockExtension.getMapColor"
    )]
    fn map_color();
}
