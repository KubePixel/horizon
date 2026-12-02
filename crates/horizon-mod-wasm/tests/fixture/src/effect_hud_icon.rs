//! The compiled guest draws speed's HUD icon itself (`effect_hud_icon`, a global client hook with a
//! drawing context). A hook has no observer gate (a host call cannot see loaded mods from the
//! client), so it only ever touches `minecraft:speed`, which no other fixture test renders.
use mod_api::*;

pub fn effect_hud_icon(event: &mut EffectHudIconEvent<'_>) -> Flow {
    if event.effect != "minecraft:speed" {
        return Flow::Continue;
    }
    let (x, y) = (event.x as f32, event.y as f32);
    event.draw.fill([x, y, x + 18.0, y + 18.0], 0xFF20_8040);
    Flow::Cancel
}
