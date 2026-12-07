//! The `supports_enchantment` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IItemExtension.supportsEnchantment`: can `enchantment` (an id such as
    /// `minecraft:sharpness`) go on `stack`'s item? Asked where the game decides an enchantment
    /// applies: `/enchant`, the anvil's enchantment merge, and a merchant's book trades.
    /// `supported` arrives with vanilla's `Enchantment.isSupportedItem`: the item is in the
    /// enchantment's `supported_items`; set it `true` or `false`. The answer is per item and
    /// enchantment: the anvil and trades run where no part can be asked, so each item's parts
    /// are asked once per registered enchantment when parts install (world open and `/reload`),
    /// with `stack` the item's default stack, and the game reads the answers stored on its
    /// enchantment registry until the next install or until its world closes. Answer from the
    /// item and `enchantment` alone. An enchanted book keeps the callers' own rule (it takes
    /// every enchantment). The enchanting table's own offers ask `is_primary_item_for`, not
    /// this. Only the `ItemPart`s attached to `stack`'s item are asked, with a read-only
    /// `Host`. Both sides, so a client's anvil preview agrees with the server.
    #[hook(
        side = "both",
        contract = "listen",
        scope = "item",
        key = "stack",
        host = "read",
        neoforge = "IItemExtension.supportsEnchantment",
        fabric = "EnchantmentEvents.ALLOW_ENCHANTING",
    )]
    fn supports_enchantment();
}
