//! The `register_model_properties` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The typed properties a mod's block entities put in their model data (NeoForge's
    /// `ModelProperty`, see `docs/design/mod-api/model-data.md`): push a `ModelProperty` each, its
    /// id `<mod id>:<path>` and one of `Bool`, `Int`, `Float`, `Enum(n)`, `Bits`, `Str` (at most 64
    /// bytes) or `Ref(identifier)`. Asked once at start, on the client, before resources load. An
    /// id that is malformed or taken is logged and left out. `block_model_data` answers with
    /// values of these properties by id.
    #[hook(
        side = "client",
        contract = "collect",
        out = "properties",
        context = "registration",
        neoforge = "ModelProperty (the typed key of ModelData.Builder.with)"
    )]
    fn register_model_properties();
}
