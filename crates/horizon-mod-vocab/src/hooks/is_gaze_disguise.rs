//! The `is_gaze_disguise` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IItemExtension.isGazeDisguise`: does `stack`, worn in a player's head slot,
    /// hide the wearer from the mobs that mind a stare: endermen and creakings? `disguise`
    /// arrives with vanilla's answer (the item is in `#minecraft:gaze_disguise_equipment`, the
    /// carved pumpkin); set it `true` or `false`. The mobs' stare checks run where no part can
    /// be asked, so each item's parts are asked once when parts install (world open and
    /// `/reload`) with `stack` the item's default stack, and the check reads that answer per
    /// item until the next install or the world closes: answer from the item alone. Only the
    /// `ItemPart`s attached to `stack`'s item are asked, on the logical server, with a
    /// read-only `Host`; an item with no such part keeps the tag's answer at the cost of one
    /// table lookup.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "item",
        key = "stack",
        host = "read",
        neoforge = "IItemExtension.isGazeDisguise"
    )]
    fn is_gaze_disguise();
}
