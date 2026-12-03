//! The font an item's text is drawn in.
pub trait Hooks {
    /// NeoForge's `IClientItemExtensions.getFont`: the font of the text the game draws for
    /// `stack`: `context` is `item_count` (the stack size over its icon, wherever icons are
    /// drawn) or `tooltip` (the name line of its tooltip, unless the name sets a font of its
    /// own). `font` arrives as `minecraft:default`; set it to a font a resource pack defines to
    /// draw in that one. The hotbar's selected-item name takes its font through `highlight_tip`'s
    /// text. Asked each frame the text is drawn, and only of the `ItemPart`s attached to
    /// `stack`'s item. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "item",
        key = "stack",
        neoforge = "IClientItemExtensions.getFont"
    )]
    fn item_font(stack: &ItemStack, context: &str, font: &mut Identifier);
}
