//! The `effect_inventory_text` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// An active effect's name and duration are about to be written in its panel beside an inventory (`IClientMobEffectExtensions.extractInventoryText`): `effect` is its id, `x` and `y` where vanilla's first line starts, `width` the room the text has. Write the effect's own text with the drawing context and set `canceled` to keep vanilla's lines out. Not asked for a compact panel, which has no text. Asked each frame the panel shows, for every effect, so a mod ignores effects it
    /// does not own. Client-side.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "canceled",
        neoforge = "IClientMobEffectExtensions.extractInventoryText",
        cancellable = true
    )]
    fn effect_inventory_text(
        draw: &mut dyn DrawContext,
        effect: &str,
        x: i32,
        y: i32,
        width: i32,
        canceled: &mut bool,
    );
}
