//! The `block_appearance` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The block state the block `state` at `pos` looks like on side `side`
    /// (`IBlockExtension.getAppearance`), for other mods to ask through
    /// `level.block_appearance(host, ...)`: a cover, a facade or another mimic block answers the
    /// state it shows, and a connected-texture model asks its neighbours. `query_state` and
    /// `query_pos` are the asking block's, when a block asks. `appearance` arrives as `state`;
    /// set it to the state shown. It does not change how the block draws: its model still does
    /// that. Asked on both sides, with the level read-only, only when a mod asks; answer the same
    /// on each and keep it a pure function of its inputs. Diverges from upstream: new hook.
    #[hook(
        side = "both",
        contract = "collect",
        out = "appearance",
        scope = "block",
        key = "state",
        host = "read",
        neoforge = "IBlockExtension.getAppearance, IBlockStateExtension.getAppearance"
    )]
    fn block_appearance();
}
