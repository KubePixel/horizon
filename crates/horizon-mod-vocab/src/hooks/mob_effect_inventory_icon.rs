//! A mob effect's own icon in the inventory's effect panel.
pub trait Hooks {
    /// `IClientMobEffectExtensions.extractInventoryIcon` for one effect: asked of the
    /// `MobEffectPart`s attached to `effect` (its id), each frame the panel shows, before the
    /// global `effect_inventory_icon` listeners, with the same arguments. Draw the icon with
    /// the drawing context and set `canceled` to keep vanilla's sprite out. Client-side.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "canceled",
        scope = "mob_effect",
        key = "effect",
        neoforge = "IClientMobEffectExtensions.extractInventoryIcon",
        cancellable = true
    )]
    fn mob_effect_inventory_icon(
        draw: &mut dyn DrawContext,
        effect: &str,
        x: i32,
        y: i32,
        canceled: &mut bool,
    );
}
