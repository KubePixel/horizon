//! The `enchantment_load` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The enchantment `id` (`minecraft:sharpness`) as its registry loads: its JSON after the data
    /// packs, before it is parsed (Fabric's `EnchantmentEvents.MODIFY`). Change its supported
    /// items, costs, levels, exclusive set or effects; a field the game cannot read afterwards
    /// falls back as for a data pack's. Called once per enchantment in id order whenever the
    /// enchantments load (the game's start, a world's open, `/reload`). It runs with no host.
    /// Both sides: a client loading its own resources hears it too.
    #[hook(
        side = "both",
        contract = "listen",
        cancellable = false,
        target = "horizon_client_lib::native_client_hooks::native_enchantment_load",
        fabric = ["EnchantmentEvents.MODIFY", "EnchantmentEvents.MODIFY_WITH_LOOKUP"],
    )]
    fn enchantment_load();
}
