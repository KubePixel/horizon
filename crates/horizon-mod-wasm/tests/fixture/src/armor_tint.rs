//! Opt-in client item part from the compiled guest: a leather chestplate's armour layers recoloured
//! and its overlay left out (`armor_layer_tint` across the wasm boundary).
use mod_api::*;

/// The native mod whose presence turns this case on (its test installs it).
pub const OBSERVER: &str = "wasm_armor_tint_observer";

struct Painted;
#[mod_api::horizon_part]
impl ItemPart for Painted {
    fn armor_layer_tint(&self, _: &dyn ClientHost, event: &mut ArmorLayerTintEvent<'_>) {
        event.tint = match event.layer {
            0 if event.tint == 0xFFA0_6540 => 0xFF11_2233,
            0 => event.tint,
            _ => 0,
        };
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key("minecraft:leather_chestplate");
    r.item_part(key, Painted);
}
