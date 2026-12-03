//! The `register_model_selectors` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Native selectors that pick a block's models from its position's model data
    /// (NeoForge's `BlockStateModel.collectParts`; see `docs/design/mod-api/model-data.md`):
    /// `register(blocks, selector)` with a `ModelSelector`, whose `select(block, data)` returns
    /// standalone model ids (`standalone_models`) to draw. It is asked on the meshing workers, pure
    /// in its inputs (the mesher remembers each answer per block and data), keeps no mutable state
    /// and gets no `Host`. A selector that panics is disabled and the block draws its blockstate
    /// model.
    /// Not on wasm: a worker callback cannot call into a wasm instance; use `register_data_models`.
    #[hook(
        side = "client",
        contract = "listen",
        context = "registration",
        neoforge = "BlockStateModel.collectParts (native form)"
    )]
    fn register_model_selectors();
}
