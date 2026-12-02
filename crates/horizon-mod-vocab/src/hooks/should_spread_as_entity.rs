//! The `should_spread_as_entity` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IClientItemExtensions.shouldSpreadAsEntity`. Whether `stack`, drawn as a dropped item (or a pickup's flying copy), shows the spread-out copies vanilla draws for a bigger stack (up to five). `spread` arrives true; set it false to draw the stack as one copy. Asked each frame the item is drawn,
    /// and only of the `ItemPart`s attached to `stack`'s item. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "item",
        key = "stack",
        neoforge = "IClientItemExtensions.shouldSpreadAsEntity"
    )]
    fn should_spread_as_entity();
}
