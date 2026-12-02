//! The `effect_inventory_icon` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// An active effect's icon is about to be drawn in its panel beside an inventory (`IClientMobEffectExtensions.extractInventoryIcon`): `effect` is its id (`minecraft:speed`, `<mod>:<path>`), `x` and `y` the corner of the 18 by 18 square vanilla draws it in. Draw the effect's own icon with the drawing context and set `canceled` to keep vanilla's sprite out; the panel's background stays. Asked each frame the panel shows, for every effect, so a mod ignores effects it
    /// does not own. Client-side.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "canceled",
        neoforge = "IClientMobEffectExtensions.extractInventoryIcon",
        cancellable = true
    )]
    fn effect_inventory_icon(
        draw: &mut dyn DrawContext,
        effect: &str,
        x: i32,
        y: i32,
        canceled: &mut bool,
    );
}
