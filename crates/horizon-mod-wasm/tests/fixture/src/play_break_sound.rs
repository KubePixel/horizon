//! Opt-in client block part from the compiled guest: glass plays its own break sound
//! (`play_break_sound` across the wasm boundary), so vanilla's stays silent.
use mod_api::*;

/// The native mod whose presence turns this case on (its test installs it).
pub const OBSERVER: &str = "wasm_play_break_sound_observer";

struct Own;
#[mod_api::horizon_part]
impl BlockPart for Own {
    fn play_break_sound(&self, _: &mut dyn ClientHost, _: &mut PlayBreakSoundEvent) -> Flow {
        Flow::Cancel
    }
}

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key("minecraft:glass");
    r.block_part(block, Own);
}
