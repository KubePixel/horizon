//! The `armor_layer_tint` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IClientItemExtensions.getArmorLayerTintColor` and `getDefaultDyeColor`: the
    /// tint of layer `layer` (0 for the first) of the equipment asset `stack` is worn with, as
    /// players, armor stands and mobs draw it. `tint` arrives with vanilla's answer as
    /// `0xAARRGGBB`: a dyeable layer's `minecraft:dyed_color`, else its colour when undyed, and
    /// white for a layer that is not dyeable. Set it to change the colour (a default dye colour
    /// is the undyed case: `stack` has no `minecraft:dyed_color`), or to 0 to leave the layer
    /// out. Asked each frame the armour is drawn, and only of the `ItemPart`s attached to
    /// `stack`'s item. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "item",
        key = "stack",
        neoforge = "IClientItemExtensions.getArmorLayerTintColor, IClientItemExtensions.getDefaultDyeColor"
    )]
    fn armor_layer_tint();
}
