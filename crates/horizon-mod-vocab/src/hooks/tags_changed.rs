//! The `tags_changed` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Which tags a reload changed (the route of `IHolderSet.addInvalidationListener`): once
    /// for each registry (`minecraft:block`, `minecraft:item`, `minecraft:fluid`) whose tag
    /// table differs from the one this side announced last, right before `tags_updated`,
    /// with `tags` the ids (`minecraft:logs`, without `#`) of the tags that were added,
    /// removed or whose members changed, sorted. The place to drop a cache for a given tag
    /// instead of every cache. The first announcement on a side lists every tag. `cause`
    /// says how the data arrived, as `tags_updated`'s does. Nothing is diffed, and the hook
    /// is not called, while no mod listens. Diverges from upstream: new hook.
    ///
    /// Runs in Reloading, like `tags_updated`.
    #[hook(
        side = "both",
        contract = "listen",
        neoforge = "IHolderSetExtension.addInvalidationListener"
    )]
    fn tags_changed();
}
