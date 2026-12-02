//! Opt-in client item part from the compiled guest: an iron chestplate's first layer uses another
//! equipment texture (`armor_layer_texture` across the wasm boundary).
use mod_api::*;

/// The native mod whose presence turns this case on (its test installs it).
pub const OBSERVER: &str = "wasm_armor_texture_observer";

struct Ruby;
#[mod_api::horizon_part]
impl ItemPart for Ruby {
    fn armor_layer_texture(&self, _: &dyn ClientHost, event: &mut ArmorLayerTextureEvent<'_>) {
        assert_eq!(
            event.texture.to_string(),
            "minecraft:entity/equipment/humanoid/iron"
        );
        let to = if event.layer == 0 {
            "ruby:entity/equipment/humanoid/ruby"
        } else {
            "ruby:entity/equipment/humanoid/missing"
        };
        *event.texture = Identifier::parse(to).unwrap();
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key("minecraft:iron_chestplate");
    r.item_part(key, Ruby);
}
