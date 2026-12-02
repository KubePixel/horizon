//! The `animal_armor_tick` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IItemExtension.onAnimalArmorTick`: a server tick of `stack`, the body armour
    /// a mob wears (a horse's armour, a wolf's, a llama's carpet), once each tick the level runs
    /// for each living mob of the level in place that wears one. `entity` is the mob and `kind`
    /// its type (`minecraft:horse`). Only the `ItemPart`s attached to `stack`'s item hear it.
    /// Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "item",
        key = "stack",
        neoforge = "IItemExtension.onAnimalArmorTick"
    )]
    fn animal_armor_tick();
}
