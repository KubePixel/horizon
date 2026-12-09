//! `mob_travel` (`LivingEntity.travel`, HEAD): a mod zeroes a mob's input or cancels its travel,
//! through the real creature pass.
use super::*;
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::chunk::Chunk;
use mod_api::ModEntry;
use std::sync::Arc;

const COW: u32 = 72;

/// RideTogether's waiting horse: `cancel` skips the travel, otherwise the input is zeroed.
struct Wait {
    cancel: bool,
}

#[mod_api::__subscriptions]
impl mod_api::Hooks for Wait {
    fn mob_travel(
        &self,
        host: &dyn mod_api::Host,
        event: &mut mod_api::MobTravelEvent<'_>,
    ) -> mod_api::Flow {
        if event.mob.entity().id() != COW {
            return mod_api::Flow::Continue;
        }
        assert!(event.mob.living().health(host).is_some(), "the mob reads");
        if self.cancel {
            return mod_api::Flow::Cancel;
        }
        *event.input = [0.0; 3];
        mod_api::Flow::Continue
    }
}

/// A cow dropped 2 blocks above a stone floor, tempted by the player's wheat 5 blocks away: where
/// it is after 60 creature ticks.
fn cow_after_a_while(game: &mut Game<'_>) -> Vec3 {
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
    let mut cow = Mob::new(COW, kind, Vec3::new(8.5, 66.0, 8.5), 0.0);
    cow.persistent = true;
    game.mobs.push(cow);
    for _ in 0..60 {
        game.tick_creature_entities().unwrap();
    }
    game.mobs.iter().find(|m| m.id == COW).unwrap().position
}

fn run(mods: mod_api::Mods) -> Vec3 {
    let mut at = Vec3::ZERO;
    mod_platform::testing::with_mods(mods, || with_game(|game| at = cow_after_a_while(game)));
    at
}

fn waiting(cancel: bool) -> mod_api::Mods {
    vec![ModEntry::new("wait", Box::new(Wait { cancel }))].into()
}

/// With no mod the cow lands and walks to the wheat; with its input zeroed it lands and stays;
/// with its travel cancelled it hangs where it was, no gravity either.
#[test]
#[ignore = "daily"]
fn a_mod_keeps_a_mob_from_travelling() {
    let vanilla = run(Vec::new().into());
    assert_eq!(vanilla.y, 64.0, "the cow lands");
    assert!(vanilla.x > 9.5, "and walks to the wheat: {vanilla:?}");

    let zeroed = run(waiting(false));
    assert_eq!(zeroed.y, 64.0, "a zeroed input still falls");
    assert_eq!((zeroed.x, zeroed.z), (8.5, 8.5), "but walks nowhere");

    let cancelled = run(waiting(true));
    assert_eq!(
        (cancelled.x, cancelled.y, cancelled.z),
        (8.5, 66.0, 8.5),
        "a cancelled travel moves nothing"
    );
}
