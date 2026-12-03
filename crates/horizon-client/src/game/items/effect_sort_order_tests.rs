#![cfg(test)]
//! A mod's say on where an active effect sorts (`effect_sort_order`): asked with the instance,
//! starting from the effect's own value.
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::effects::EffectInstance;
use mod_api::{Hooks, ModEntry};

struct Sorter;
#[mod_api::__subscriptions]
impl Hooks for Sorter {
    fn effect_sort_order(&self, _: &dyn mod_api::ClientHost, event: &mut mod_api::EffectSortOrderEvent<'_>) {
        if event.effect == "minecraft:speed" {
            event.sort_order = 1000 * event.amplifier + event.duration;
        }
    }
}

#[test]
#[ignore = "daily"]
fn an_effects_sort_order_is_asked_with_its_instance() {
    let mods = vec![ModEntry::new("sorter", Box::new(Sorter))];
    mod_platform::testing::with_mods(mods.into(), || {
        with_game(|game| {
            let speed = EffectInstance::new("speed", 50, 2);
            let poison = EffectInstance::new("poison", 50, 2);
            assert_eq!(game.effect_sort_order(&speed, -1), 2050);
            assert_eq!(game.effect_sort_order(&poison, 7), 7);
        });
    });
}

/// With no listener the effect's own value stands.
#[test]
#[ignore = "daily"]
fn without_a_listener_the_effects_own_sort_order_stands() {
    with_game(|game| {
        let speed = EffectInstance::new("speed", 50, 2);
        assert_eq!(game.effect_sort_order(&speed, 42), 42);
    });
}
