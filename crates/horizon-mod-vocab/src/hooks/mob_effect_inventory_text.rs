//! A mob effect's own text in the inventory's effect panel.
pub trait Hooks {
    /// `IClientMobEffectExtensions.extractInventoryText` for one effect: asked of the
    /// `MobEffectPart`s attached to `effect` (its id), each frame the panel shows (not a compact
    /// one), before the global `effect_inventory_text` listeners, with the same arguments.
    /// Write the text with the drawing context and set `canceled` to keep vanilla's lines out.
    /// Client-side.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "canceled",
        scope = "mob_effect",
        key = "effect",
        neoforge = "IClientMobEffectExtensions.extractInventoryText",
        cancellable = true
    )]
    fn mob_effect_inventory_text(
        draw: &mut dyn DrawContext,
        effect: &str,
        x: i32,
        y: i32,
        width: i32,
        canceled: &mut bool,
    );
}
