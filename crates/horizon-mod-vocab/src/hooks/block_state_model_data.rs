//! The `block_state_model_data` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The model data a block adds at `pos` (NeoForge's `IBlockExtension.getModelData`), for the
    /// parts attached to the block `state`: push a `ModelEntry` per property that is set, by the
    /// id `register_model_properties` gave it. Asked on the client thread in the same tick-end
    /// pass as `block_model_data`, once for each position that asked with
    /// `request_model_data_update`, after the mod block entity there (if any) answered, so the
    /// block can supplement or override its entity's entries (a later entry for a property
    /// replaces an earlier one), and a block with no block entity can hold data at all. The
    /// position is not asked on its own when the block is placed: a mod requests it, as for an
    /// entity. Limits and remeshing are those of `block_model_data`. Client-side.
    #[hook(
        side = "client",
        contract = "collect",
        out = "data",
        scope = "block",
        key = "state",
        neoforge = "IBlockExtension.getModelData"
    )]
    fn block_state_model_data();
}
