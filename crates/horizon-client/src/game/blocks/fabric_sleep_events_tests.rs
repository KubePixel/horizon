#![cfg(test)]
//! Fabric's `EntitySleepEvents.ALLOW_BED`, `MODIFY_SLEEPING_DIRECTION` and
//! `SET_BED_OCCUPATION_STATE` through the game's own sleep path: `allow_bed`,
//! `sleeping_direction` and `bed_occupation`'s sleeper.
use super::Game;
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::{chunk::Chunk, motion::PlayerMotion};
use horizon_core::geometry::Vec3;
use horizon_world::registry::BlockStateId;
use mod_api::{Direction, Flow, Hooks, LivingRef, ServerHost};
use std::sync::{Arc, Mutex};

/// The hay block this mod sleeps on, facing the way it says.
const BAG: [i32; 3] = [6, 64, 7];
/// A hay block no mod takes for a bed.
const HAY: [i32; 3] = [6, 64, 11];
/// The head of a red bed this mod refuses.
const REFUSED: [i32; 3] = [12, 64, 2];

struct SleepingBag;
#[mod_api::__subscriptions]
impl Hooks for SleepingBag {
    fn allow_bed(&self, _: &dyn mod_api::Host, e: &mut mod_api::AllowBedEvent) {
        match e.pos {
            BAG => e.is_bed = true,
            REFUSED => e.is_bed = false,
            _ => {}
        }
    }
    fn sleeping_direction(
        &self,
        _: &dyn mod_api::Host,
        e: &mut mod_api::SleepingDirectionEvent<'_>,
    ) {
        if e.pos == BAG {
            *e.direction = Some(Direction::East);
        }
    }
}

fn with_probe(hooks: impl Hooks + 'static, test: impl FnOnce(&mut Game<'_>)) {
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("sleep", Box::new(hooks))].into();
    mod_platform::testing::with_mods(mods, || {
        with_game(|game| {
            game.world
                .chunks
                .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
            // `Level.isDarkOutside`: midnight, so a bed may be slept in.
            game.world.day_time = 18_000;
            test(game)
        })
    });
}

fn state(game: &Game<'_>, name: &str, props: &[(&str, &str)]) -> BlockStateId {
    let registry = game.pack.assets.registry;
    let mut state = registry
        .state(registry.default_state(name).unwrap())
        .unwrap()
        .clone();
    for (k, v) in props {
        state.properties.insert((*k).into(), (*v).into());
    }
    registry.id(&state).unwrap()
}

fn stand(game: &mut Game<'_>, x: f64, z: f64) {
    game.player = Some(PlayerMotion::new(game.motion, Vec3::new(x, 64.0, z)).unwrap());
    game.previous_position = game.player.as_ref().unwrap().position;
}

/// `ALLOW_BED` and `MODIFY_SLEEPING_DIRECTION`: a mod lets a player sleep on a
/// block of its own, lying the way it chose (the foot it places decides the
/// reach), keeps them asleep there, and refuses a vanilla bed.
#[test]
#[ignore = "daily"]
fn a_mod_takes_a_block_for_a_bed_lies_the_sleeper_its_way_and_refuses_a_bed() {
    with_probe(SleepingBag, |game| {
        let hay = state(game, "minecraft:hay_block", &[]);
        game.world.set(BAG[0], BAG[1], BAG[2], hay).unwrap();
        game.world.set(HAY[0], HAY[1], HAY[2], hay).unwrap();
        // Out of reach of the bag itself (more than 3 blocks west of its centre)
        // but in reach of the foot one block west of it, where the mod's east
        // direction puts it.
        stand(game, 2.6, 7.5);
        game.try_sleep(BAG);
        assert_eq!(game.sleeping, Some(BAG), "the mod's block is a bed");
        let lying = game.player.as_ref().unwrap().position;
        assert_eq!(lying, Vec3::new(6.5, 65.125, 7.5), "on top of the hay");
        for _ in 0..3 {
            game.tick_sleep();
        }
        assert_eq!(game.sleeping, Some(BAG), "still a bed every tick");
        let camera = game.perspective_camera_entity().unwrap();
        assert_eq!(
            camera.living.unwrap().sleeping,
            Some(Some(270.0)),
            "the camera lies east, as the mod chose"
        );
        game.wake_up(true, true);
        assert!(game.sleeping.is_none());

        stand(game, 6.5, 12.5);
        game.try_sleep(HAY);
        assert!(game.sleeping.is_none(), "plain hay is no bed");

        let foot = state(game, "minecraft:red_bed", &[("part", "foot")]);
        let head = state(game, "minecraft:red_bed", &[("part", "head")]);
        game.world
            .set(REFUSED[0], 64, REFUSED[2] + 1, foot)
            .unwrap();
        game.world.set(REFUSED[0], 64, REFUSED[2], head).unwrap();
        stand(game, 12.5, 3.5);
        game.try_sleep(REFUSED);
        assert!(game.sleeping.is_none(), "the mod refused the red bed");
    });
}

struct Occupation(Arc<Mutex<Vec<(Option<LivingRef>, bool)>>>);
#[mod_api::__subscriptions]
impl Hooks for Occupation {
    fn bed_occupation(
        &self,
        _: &mut dyn ServerHost,
        e: &mut mod_api::BedOccupationEvent<'_>,
    ) -> Flow {
        self.0.lock().unwrap().push((e.sleeper, e.occupied));
        Flow::Continue
    }
}

/// `SET_BED_OCCUPATION_STATE`: the player lying down and getting up is the
/// sleeper the bed's occupation names, both times.
#[test]
#[ignore = "daily"]
fn bed_occupation_names_the_player_who_lies_down_and_gets_up() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    with_probe(Occupation(heard.clone()), |game| {
        let foot = state(game, "minecraft:red_bed", &[("part", "foot")]);
        let head = state(game, "minecraft:red_bed", &[("part", "head")]);
        game.world.set(2, 64, 3, foot).unwrap();
        game.world.set(2, 64, 2, head).unwrap();
        stand(game, 2.5, 3.5);
        game.try_sleep([2, 64, 2]);
        assert_eq!(game.sleeping, Some([2, 64, 2]));
        game.wake_up(true, true);
        game.free_left_beds();
        let player = game.effect_living_ref(None);
        assert!(player.is_some());
        assert_eq!(*heard.lock().unwrap(), [(player, true), (player, false)]);
    });
}
