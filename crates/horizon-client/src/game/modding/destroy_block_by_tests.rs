#![cfg(test)]
//! `LevelRef::destroy_block_by` (`Level.destroyBlock(pos, drop, entity)`): the
//! `block_destroy` game event names the breaker, where `destroy_block` names nobody.
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::{chunk::Chunk, items::ItemStack};
use horizon_client_core::who::EventSource;
use std::sync::{Arc, Mutex};

const SENSOR: (i32, i32, i32) = (1, 64, 1);
const STONE: [i32; 3] = [3, 64, 1];

/// The cause of each `block_destroy` game event.
struct Heard(Arc<Mutex<Vec<Option<u32>>>>);
#[mod_api::__subscriptions]
impl mod_api::Hooks for Heard {
    fn vanilla_game_event(
        &self,
        _: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::VanillaGameEventEvent<'_>,
    ) -> mod_api::Flow {
        if event.event == "minecraft:block_destroy" {
            self.0.lock().unwrap().push(event.cause);
        }
        mod_api::Flow::Continue
    }
}

/// The source of the vibration the sensor took, clearing it.
fn heard_source(game: &mut crate::game::Game<'_>) -> Option<Option<EventSource>> {
    match game.world.block_entities.get_mut(&SENSOR) {
        Some(horizon_client::containers::BlockEntity::Sculk(entity)) => entity
            .vibration
            .selector
            .current
            .take()
            .map(|(info, _)| info.source),
        _ => panic!("no sensor"),
    }
}

/// A sculk sensor and a mod's game event listener hear the breaker a mod names, and
/// nobody for a plain `destroy_block`; a stale breaker breaks nothing.
#[test]
#[ignore = "daily"]
fn the_block_destroy_event_names_the_breaker() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new(
        "heard",
        Box::new(Heard(heard.clone())),
    )]
    .into();
    mod_platform::testing::with_mods(mods, || {
        with_game(|game| {
            game.options.dedicated = Some(Vec::new());
            game.sculk_prepare();
            game.world
                .chunks
                .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
            let registry = &game.pack.assets.registry;
            let sensor = registry.default_state("minecraft:sculk_sensor").unwrap();
            let stone = registry.default_state("minecraft:stone").unwrap();
            game.world
                .set(SENSOR.0, SENSOR.1, SENSOR.2, sensor)
                .unwrap();
            game.sculk_sync_index();
            game.spawn_item(
                ItemStack::new("minecraft:stick", 1),
                [12.5, 64.0, 1.5],
                [0.0; 3],
                0,
            );
            let id = game.dropped[0].id;
            let breaker = game.entity(id).unwrap();
            let level = game.level(game.dim.id()).unwrap();

            game.world.set(STONE[0], STONE[1], STONE[2], stone).unwrap();
            assert!(
                game.level_destroy_block(level, STONE, false, None, false)
                    .is_some()
            );
            assert_eq!(heard_source(game), Some(None), "destroy_block: no source");

            game.world.set(STONE[0], STONE[1], STONE[2], stone).unwrap();
            let broke = game.level_destroy_block_by(level, STONE, false, None, false, breaker);
            assert!(broke.is_some());
            assert_eq!(
                game.world.block(STONE[0], STONE[1], STONE[2]),
                game.world.air
            );
            assert_eq!(heard_source(game), Some(Some(EventSource::Entity(id))));
            assert_eq!(*heard.lock().unwrap(), [None, Some(id)]);

            game.world.set(STONE[0], STONE[1], STONE[2], stone).unwrap();
            let stale = mod_api::EntityRef::new(
                mod_api::WorldEpoch::new(breaker.epoch().get().wrapping_add(1)),
                breaker.id(),
            );
            assert!(
                game.level_destroy_block_by(level, STONE, false, None, false, stale)
                    .is_none()
            );
            assert_eq!(game.world.block(STONE[0], STONE[1], STONE[2]), stone);
        });
    });
}
