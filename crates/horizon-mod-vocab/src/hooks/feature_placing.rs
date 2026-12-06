//! The `feature_placing` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A configured feature of the game is about to place at `origin` during world generation
    /// (vanilla's `Feature.place`, the method Mixins inject at the head of for `LakeFeature`,
    /// `GeodeFeature`, `TreeFeature`, `UnderwaterMagmaFeature` and the basalt columns
    /// feature). `feature` is the feature's type id (`minecraft:lake`, `minecraft:geode`,
    /// `minecraft:tree`, `minecraft:underwater_magma`, `minecraft:stepped_column_cluster`
    /// for 26.3's basalt columns), `structures` lists every start the generating chunk
    /// refers to whose box or piece holds `origin`, as `level_structures_at` reports them.
    /// Set `cancel` to place nothing: the feature counts as one that did not place, as after
    /// a vanilla feature that returned false, and draws nothing from its random. Server-side,
    /// on the worldgen worker threads, with the server's worldgen `context`: no `Host`, no
    /// writes.
    #[notes = r#"## Keeping vanilla features out of a structure

- **`feature_placing(context, event)`**: the place Mixins hook `Feature.place` for (Cataclysm, YUNG's API, Moog's Structure Lib: "no lakes, geodes, trees, magma or basalt inside my structure"). It fires after the placed feature's placement modifiers chose `event.origin` and before the feature writes, for every game feature except the selectors that only pick another one (`sequence`, `overlay`, the random selectors): those place their children, which fire themselves. Features a mod registered with `register_feature` fire it too, under their own id.
- **`event.structures`** holds one `StructureAt` per start of the chunk's references whose box (`in_box`) or piece (`in_piece`) holds the origin, so `!event.structures.is_empty()` is the usual veto test, and `in_piece` lets a mod keep the box's empty corners free. Structure starts are made before features, so every start that can reach the origin is listed.
- **Determinism.** It runs on the worldgen worker threads: answer from the arguments alone, so that the same seed gives the same world.
- **Cost.** With no listener the generator pays one subscription check per feature; the structure list is built only when a mod listens."#]
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        context = "worldgen",
        target = "mod_api::world::feature_rules::native_feature_placing",
        neoforge = "none (a Mixin target in NeoForge: Feature.place of LakeFeature, GeodeFeature, TreeFeature, UnderwaterMagmaFeature)"
    )]
    fn feature_placing();
}
