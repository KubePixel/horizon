//! The `replace_layer_definitions` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Vanilla entity model layers a mod builds anew (vanilla's `EntityModelSet.vanilla`, where
    /// `LayerDefinitions.createRoots` fills the model set): push each one's vanilla id,
    /// `minecraft:<model>#<layer>` as `entity-models.json` names it (`minecraft:zombie#main`),
    /// and the `LayerDefinition` that takes its place. Asked once at start, on the client, after
    /// `register_layer_definitions`; every later read of the model set (the mobs' models at each
    /// resource load, `bake_layer`, skulls, armour stands) bakes the mod's definition instead.
    /// The first mod to name a layer keeps it; an id vanilla lacks or not in vanilla's namespace
    /// is logged and left out. The block entities' own model loader (chests, signs, beds) reads
    /// vanilla's layers still. NeoForge has no counterpart; Fabric mods (Entity Model Features,
    /// Fusion) mixin into `EntityModelSet.vanilla`.
    #[hook(
        side = "client",
        contract = "collect",
        out = "layers",
        context = "registration",
        neoforge = "none (vanilla EntityModelSet.vanilla)"
    )]
    fn replace_layer_definitions();
}
