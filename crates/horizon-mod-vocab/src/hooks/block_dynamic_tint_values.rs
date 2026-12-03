//! The `block_dynamic_tint_values` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The dynamic tint values of the block `state` at `pos` (NeoForge's
    /// `IClientBlockExtensions.collectDynamicTintValues`), asked on the client thread for wasm and native
    /// parts alike: push the colours (0xRRGGBB) by tint index. Asked at the end of the tick for a position
    /// that asked with `request_model_data_update`, and automatically for a position whose block now has a
    /// part answering this hook (when it is written and when its chunk loads). The list is stored per
    /// position in the copy-on-write per-section store, a changed list remeshes the sections that can show
    /// it, and the mesher applies it as it applies `BlockTintSource::collect_dynamic_tint_values`: a face of a
    /// block with a tint source whose tint index `i` has a value takes `values[i]`, else the source's own
    /// colour. A list from this hook wins over the source's worker callback for the same index. With no
    /// part answering, nothing is asked, stored or captured. Client-side.
    #[hook(
        side = "client",
        contract = "collect",
        out = "values",
        scope = "block",
        key = "state",
        neoforge = "IClientBlockExtensions.collectDynamicTintValues"
    )]
    fn block_dynamic_tint_values();
}
