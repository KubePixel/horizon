//! The `can_be_hurt_by` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IItemExtension.canBeHurtBy`: can `stack` be hurt by damage of type
    /// `damage_type` (`minecraft:lava`, `minecraft:explosion`...)? `hurt` arrives with vanilla's
    /// answer (`ItemStack.canBeHurtBy`: false when the stack's `damage_resistant` component lists
    /// the type). Set it `false` to make the item immune, `true` to take that away. Asked wherever
    /// vanilla asks the stack: a dropped item hit by any damage (fire, lava, cactus, explosions,
    /// lightning, `/damage`) and worn armour losing durability. Only the `ItemPart`s attached to
    /// `stack`'s item are asked; answer from the stack and the type alone, and fast: a burning
    /// item asks every tick. An item with no such part costs one table lookup.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "item",
        key = "stack",
        host = "read",
        neoforge = "IItemExtension.canBeHurtBy"
    )]
    fn can_be_hurt_by();
}
