//! The `register_data_models` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Blocks whose model is picked from their position's model data (NeoForge's
    /// `BlockStateModel.collectParts` reading `BlockAndTintGetter.getModelData`; see
    /// `docs/design/mod-api/model-data.md`): push a `DataModel` per block, its `parts` each a
    /// standalone model id (`standalone_models`) and a `DataCondition` over a property of
    /// `register_model_properties` (`Always`, `BitSet`, `Equals`). A position of that block that has
    /// model data draws the parts whose condition holds, in order; with none it draws the block's
    /// blockstate model. The condition is evaluated by the mesher, so it works for wasm mods too.
    /// An unknown block, model or property is logged and left out. Asked once at start, on the
    /// client, before resources load, and bound again at every resource load.
    #[hook(
        side = "client",
        contract = "collect",
        out = "models",
        context = "registration",
        neoforge = "BlockStateModel.collectParts (declarative form)"
    )]
    fn register_data_models();
}
