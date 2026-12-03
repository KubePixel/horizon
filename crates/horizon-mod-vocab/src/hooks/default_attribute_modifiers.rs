//! The `default_attribute_modifiers` hook: declarations the mod API generator reads (see
//! `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IItemExtension.getDefaultAttributeModifiers`: the attribute modifiers `stack`
    /// grants, starting from its own `minecraft:attribute_modifiers` or its item's. Add, replace
    /// or remove entries in `modifiers`; what is left is what every reader of the stack's
    /// modifiers uses (the equipment of players, mobs, armor stands and the dragon, mobs' gear
    /// choices, the attribute sync and the tooltip), after which [`Hooks::item_attribute_modifier`]
    /// still edits the result. A worn stack is asked again only when it changes
    /// (`ItemStack.matches`), so the answer must be the same for the same stack. Only the
    /// `ItemPart`s attached to `stack`'s item are asked, on the server and on a client (its
    /// tooltips); answer from the stack alone. It is asked wherever the engine reads modifiers,
    /// so it takes no `Host`. An item with no such part costs one table lookup.
    #[hook(
        side = "both",
        contract = "listen",
        scope = "item",
        key = "stack",
        target = "mod_api::item::item_attributes::native_default_attribute_modifiers",
        neoforge = "IItemExtension.getDefaultAttributeModifiers"
    )]
    fn default_attribute_modifiers();
}
