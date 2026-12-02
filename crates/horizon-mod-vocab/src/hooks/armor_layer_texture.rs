//! The `armor_layer_texture` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IClientItemExtensions.getArmorTexture`: the texture layer `layer` (0 for the
    /// first) of the worn `stack` draws, as players, armor stands and mobs draw armour.
    /// `texture` arrives with the layer's own, a full sprite id such as
    /// `minecraft:entity/equipment/humanoid/iron`; set it to draw another. The texture must be
    /// one the equipment atlas has (one an equipment asset names); an unknown one draws the
    /// layer's own. Asked each frame the armour is drawn, before a resource pack's CIT armour
    /// rule, and only of the `ItemPart`s attached to `stack`'s item. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "item",
        key = "stack",
        neoforge = "IClientItemExtensions.getArmorTexture"
    )]
    fn armor_layer_texture(stack: &ItemStack, layer: u32, texture: &mut Identifier);
}
