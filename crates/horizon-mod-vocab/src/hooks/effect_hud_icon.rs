//! The `effect_hud_icon` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// An active effect's icon is about to be drawn among the HUD's effect icons, over its
    /// background (`IClientMobEffectExtensions.extractHudIcon`): `effect` is its id
    /// (`minecraft:speed`, `<mod>:<path>`), `x`, `y`, `width` and `height` the 18 by 18 square
    /// vanilla draws it in, `alpha` the fade vanilla gives an effect running out (1 otherwise).
    /// Draw the effect's own icon with the drawing context and set `canceled` to keep vanilla's
    /// sprite out; the background stays. Asked each frame the HUD shows the icon, for every
    /// effect, so a mod ignores effects it does not own. Client-side.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "canceled",
        neoforge = "IClientMobEffectExtensions.extractHudIcon",
        cancellable = true
    )]
    fn effect_hud_icon(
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
