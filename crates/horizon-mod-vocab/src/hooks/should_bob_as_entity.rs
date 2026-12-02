//! The `should_bob_as_entity` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IClientItemExtensions.shouldBobAsEntity`. Whether `stack`, drawn as a dropped item (or a pickup's flying copy), bobs up and down as vanilla's do. `bob` arrives true; set it false to keep the item at rest height while it still spins. Asked each frame the item is drawn,
    /// and only of the `ItemPart`s attached to `stack`'s item. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "item",
        key = "stack",
        neoforge = "IClientItemExtensions.shouldBobAsEntity"
    )]
    fn should_bob_as_entity();
}
