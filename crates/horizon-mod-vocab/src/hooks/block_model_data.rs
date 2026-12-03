//! The `block_model_data` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The model data of the mod block entity at `pos` (NeoForge's
    /// `IBlockEntityExtension.getModelData`): push a `ModelEntry` per property that is set, by the
    /// id `register_model_properties` gave it. Asked on the client thread, not on the render path:
    /// once for each copy that asked with `request_model_data_update`, at the end of the tick, so
    /// many requests in a tick cost one answer each. When the answer differs from the last one the
    /// sections that can show it are remeshed; an equal one remeshes nothing. A value of the wrong
    /// type or past a limit (16 properties, 256 encoded bytes, 64 KiB a section) drops the
    /// position's data and is logged once. A model reads the data through
    /// `BlockAndTintGetter::model_data` in the mesh job. Client-side.
    #[hook(
        side = "client",
        contract = "collect",
        out = "data",
        scope = "block_entity",
        key = "block",
        neoforge = "IBlockEntityExtension.getModelData"
    )]
    fn block_model_data();
}
