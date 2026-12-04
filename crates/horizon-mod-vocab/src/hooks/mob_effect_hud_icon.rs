//! A mob effect's own HUD icon.
pub trait Hooks {
    /// `IClientMobEffectExtensions.extractHudIcon` for one effect: asked of the `MobEffectPart`s
    /// attached to `effect` (its id), each frame the HUD is about to draw that effect's icon
    /// among the effect icons, before the global `effect_hud_icon` listeners, with the same
    /// arguments. Draw the icon with the drawing context and set `canceled` to keep vanilla's
    /// sprite out; the background stays. Client-side.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "canceled",
        scope = "mob_effect",
        key = "effect",
        neoforge = "IClientMobEffectExtensions.extractHudIcon",
        cancellable = true
    )]
    fn mob_effect_hud_icon(
        draw: &mut dyn DrawContext,
        effect: &str,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        alpha: f32,
        canceled: &mut bool,
    );
}
