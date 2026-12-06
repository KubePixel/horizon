//! The `end_platform_create` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The End's arrival platform is about to be built (`EndPlatformFeature.createEndPlatform`,
    /// called when something arrives in the End through a portal or a player's first arrival).
    /// `dimension` is the level the platform is built in (`minecraft:the_end`), `origin` the
    /// block at the centre of the obsidian floor, and `drop_blocks` whether the blocks it
    /// replaces drop as items (true for a portal arrival). Set `cancel` to build nothing: the
    /// arrival still happens at the same spot and `portal_create` still reports it, so a mod
    /// that draws its own platform (YUNG's Better End Island) places it from this hook or from
    /// `portal_create`. Server-side. The placed feature `minecraft:end_platform` that worldgen
    /// can run is not asked.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        neoforge = "none (a Mixin target in NeoForge: EndPlatformFeature.createEndPlatform)",
        cancellable = true
    )]
    fn end_platform_create();
}
