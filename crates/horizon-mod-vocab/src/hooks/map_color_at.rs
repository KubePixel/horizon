//! The `map_color_at` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The map color of the block `state` at `pos` (`IBlockExtension.getMapColor` with its level and position): the
    /// id of a vanilla `MapColor` (0 to 61, 0 is transparent and the map looks through it to the block
    /// below). `default_color` is the state's own. Answer `Some(id)` to replace it, `None` to leave it to
    /// `map_color` and then the state's own. Asked at each position the map scan reads, on the server, with a
    /// read-only host: a part that declares this pays one call per scanned block, so keep it short and prefer
    /// `map_color` when the answer depends only on the state. A color above 61 is refused. With no part attached to the state,
    /// the cost is one table lookup. Diverges from upstream: new hook.
    #[hook(
        side = "server",
        contract = "replace",
        out = "color",
        scope = "block",
        key = "state",
        host = "read",
        neoforge = "IBlockExtension.getMapColor"
    )]
    fn map_color_at();
}
