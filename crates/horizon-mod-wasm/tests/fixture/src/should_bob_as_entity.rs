//! Opt-in client item part from the compiled guest: a dropped stick neither bobs nor spreads
//! (`should_bob_as_entity` / `should_spread_as_entity` across the wasm boundary).
use mod_api::*;

/// The native mod whose presence turns this case on (its test installs it).
pub const OBSERVER: &str = "wasm_bob_as_entity_observer";

struct Still;
#[mod_api::horizon_part]
impl ItemPart for Still {
    fn should_bob_as_entity(&self, _: &dyn ClientHost, event: &mut ShouldBobAsEntityEvent<'_>) {
        assert_eq!(event.stack.count(), 3);
        event.bob = false;
    }
    fn should_spread_as_entity(
        &self,
        _: &dyn ClientHost,
        event: &mut ShouldSpreadAsEntityEvent<'_>,
    ) {
        event.spread = false;
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key("minecraft:stick");
    r.item_part(key, Still);
}
