//! The `creative_search_refreshed` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The creative inventory's search tab worked out its list again for `query` (vanilla's
    /// `CreativeModeInventoryScreen.refreshSearchResults`, which Fabric mods patch with Mixin to
    /// react to or reorder the results): `items` comes in as the stacks the search found, in the
    /// grid's order (every search item for an empty query, tag matches after `#`, name and tooltip
    /// matches otherwise). Remove, reorder, replace or add stacks and the grid shows the new list
    /// until the query, the tab or the language changes; empty stacks disappear. Told once per new
    /// list, when the search tab next shows or is clicked after its query changed. Not told for
    /// the other tabs. Client-side.
    #[hook(
        side = "client",
        contract = "collect",
        out = "items",
        neoforge = "none (vanilla CreativeModeInventoryScreen.refreshSearchResults; NeoForge adds no event for it)"
    )]
    fn creative_search_refreshed();
}
