//! Opt-in client block part from the compiled guest: glass draws its own mining crumb and break
//! burst (`add_hit_effects` / `add_destroy_effects` across the wasm boundary).
use mod_api::*;

/// The native mod whose presence turns this case on (its test installs it).
pub const OBSERVER: &str = "wasm_hit_effects_observer";

struct Own;
#[mod_api::horizon_part]
impl BlockPart for Own {
    fn add_hit_effects(&self, _: &mut dyn ClientHost, event: &mut AddHitEffectsEvent) -> Flow {
        assert_eq!(event.face, Direction::West);
        Flow::Cancel
    }
    fn add_destroy_effects(&self, _: &mut dyn ClientHost, _: &mut AddDestroyEffectsEvent) -> Flow {
        Flow::Cancel
    }
}

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key("minecraft:glass");
    r.block_part(block, Own);
}
