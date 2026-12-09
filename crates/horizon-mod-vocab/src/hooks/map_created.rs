//! The `map_created` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A new map's data was made as map `id` (vanilla's `MapItemSavedData` constructor through
    /// `createFresh`, which Fabric mods such as Map Distance Fix and MoreCulling patch with Mixin):
    /// centred on block `center` (x, z) at `scale` (0 is 1 block a pixel, 4 is 16) in `dimension`.
    /// Told for an empty map used, an exploration map, a cartography table's zoomed or locked copy
    /// and a mod's new map, once the data is stored, so the host's map reads already see it. Not
    /// told for a map loaded from the save, nor for a server's map a client is sent. Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "none (vanilla MapItemSavedData.<init>; NeoForge adds no event for it)"
    )]
    fn map_created();
}
