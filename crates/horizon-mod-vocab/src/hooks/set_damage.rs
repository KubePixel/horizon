//! The `set_damage` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// `IItemExtension.setDamage`: the engine is about to store `damage` as the wear of `stack`
    /// (`ItemStack.setDamageValue`). Every engine write goes through one funnel: a tool or
    /// armour piece taking wear, mending and the glide wear, the anvil's and the grindstone's
    /// result, an item modifier or a loot table's `set_damage` function, the repair recipe's result. Change `damage` and that value is stored
    /// (kept inside `0..=max_damage` by the engine, as vanilla clamps it); leave it and the
    /// requested one stands. `stack` still holds the old wear. Only the `ItemPart`s attached to
    /// `stack`'s item hear it: an item with none costs one table lookup. A mod's own
    /// `ItemStack::set_damage` stores what the mod asks and is not asked. Server-side.
    #[hook(
        side = "server",
        host = "read",
        contract = "listen",
        scope = "item",
        key = "stack",
        cancellable = false,
        neoforge = "IItemExtension.setDamage"
    )]
    fn set_damage();
}
