//! `tempt_goal_stop`: the calm-down vanilla's `TemptGoal.stop` sets, and a mod's rewrite of it,
//! through the real creature pass.
use super::*;
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::chunk::Chunk;
use mod_api::ModEntry;
use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};

/// No Animal Tempt Delay: the calm-down goes back to 0 at the end of `stop`.
struct NoDelay(Arc<AtomicU32>);

#[mod_api::__subscriptions]
impl mod_api::Hooks for NoDelay {
    fn tempt_goal_stop(&self, _: &dyn mod_api::Host, event: &mut mod_api::TemptGoalStopEvent) {
        assert_eq!(event.mob.entity().id(), 71);
        self.0.store(event.calm_down as u32, Ordering::Relaxed);
        event.calm_down = 0;
    }
}

const COW: u32 = 71;

fn tempted(game: &Game<'_>) -> bool {
    game.mobs
        .iter()
        .find(|m| m.id == COW)
        .unwrap()
        .ai
        .goals
        .is_running("Tempt")
}

/// A cow follows the player's wheat, loses it when the player puts it away,
/// and the wheat comes back: the ticks until the cow follows again.
fn ticks_until_it_follows_again(game: &mut Game<'_>) -> u32 {
    game.options.dedicated = Some(Vec::new());
    game.world
        .chunks
        .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
    let stone = game
        .pack
        .assets
        .registry
        .default_state("minecraft:stone")
        .unwrap();
    for x in 0..16 {
        for z in 0..16 {
            game.world.set(x, 63, z, stone).unwrap();
        }
    }
    game.player = Some(
        horizon_client::motion::PlayerMotion::new(game.motion, Vec3::new(13.5, 64.0, 8.5)).unwrap(),
    );
    game.inventory[game.selected] = Some(ItemStack::new("minecraft:wheat", 1));
    let kind = game.res.mob_types().get("minecraft:cow").unwrap().clone();
    let mut cow = Mob::new(COW, kind, Vec3::new(8.5, 64.0, 8.5), 0.0);
    cow.persistent = true;
    cow.on_ground = true;
    game.mobs.push(cow);
    let tick = |game: &mut Game<'_>| game.tick_creature_entities().unwrap();
    for _ in 0..4 {
        tick(game);
    }
    assert!(tempted(game), "the cow follows the wheat");
    let wheat = game.inventory[game.selected].take();
    for _ in 0..4 {
        tick(game);
    }
    assert!(!tempted(game), "the cow stops once the wheat is put away");
    game.inventory[game.selected] = wheat;
    (1..=200)
        .find(|_| {
            tick(game);
            tempted(game)
        })
        .expect("the cow follows the wheat again")
}

/// Vanilla's `TemptGoal.stop` sets `calmDown = reducedTickDelay(100)` (50), and every `canUse`
/// check counts it down before looking for a player; the goal selector checks every other
/// tick, so the cow ignores the wheat for about 100 ticks. A mod writing 0 makes it follow on its
/// next check.
#[test]
#[ignore = "daily"]
fn a_mod_lets_a_tempted_cow_follow_food_again_at_once() {
    let mut vanilla = 0;
    mod_platform::testing::with_mods(Vec::new().into(), || {
        with_game(|game| vanilla = ticks_until_it_follows_again(game));
    });
    assert!(
        (95..=105).contains(&vanilla),
        "with no mod the cow waits the vanilla calm-down (about 100 ticks), took {vanilla}"
    );

    let heard = Arc::new(AtomicU32::new(u32::MAX));
    let mut modded = 0;
    let mods: mod_api::Mods = vec![ModEntry::new(
        "no-animal-tempt-delay",
        Box::new(NoDelay(heard.clone())),
    )]
    .into();
    mod_platform::testing::with_mods(mods, || {
        with_game(|game| modded = ticks_until_it_follows_again(game));
    });
    assert_eq!(
        heard.load(Ordering::Relaxed),
        50,
        "the hook hears vanilla's reducedTickDelay(100)"
    );
    assert!(
        modded <= 2,
        "with the calm-down at 0 the cow follows on its next check, took {modded}"
    );
}
