#![cfg(test)]
//! `bed_occupation` (Fabric's `EntitySleepEvents.SET_BED_OCCUPATION_STATE`): a listener hears a
//! bed being marked occupied or freed, and one that handles it leaves the block alone.
use crate::game::native_entity_refs::tests::{run_fresh_cases, with_game};
use mod_api::{BedOccupationEvent, Flow, Hooks, ServerHost};
use std::sync::Mutex;

static CALLS: Mutex<Vec<(String, [i32; 3], bool)>> = Mutex::new(Vec::new());

struct OwnBed;
#[mod_api::__subscriptions]
impl Hooks for OwnBed {
    fn bed_occupation(&self, _: &mut dyn ServerHost, e: &mut BedOccupationEvent<'_>) -> Flow {
        CALLS
            .lock()
            .unwrap()
            .push((e.dimension.into(), e.pos, e.occupied));
        // The bed at x 7 is this mod's own: it marks it itself.
        if e.pos[0] == 7 {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}

fn red_bed(game: &mut crate::game::Game<'_>, pos: [i32; 3]) {
    let registry = &game.pack.assets.registry;
    let head = registry
        .resolve(&horizon_world::chunk::BlockState {
            name: "minecraft:red_bed".into(),
            properties: [("facing", "north"), ("occupied", "false"), ("part", "head")]
                .into_iter()
                .map(|(k, v)| (k.into(), v.into()))
                .collect(),
        })
        .unwrap();
    game.world.set(pos[0], pos[1], pos[2], head).unwrap();
}

fn occupied(game: &crate::game::Game<'_>, pos: [i32; 3]) -> Option<String> {
    let state = game.world.block(pos[0], pos[1], pos[2]);
    let state = game.pack.assets.registry.state(state).unwrap();
    state.properties.get("occupied").cloned()
}

#[test]
#[ignore = "daily"]
fn a_mod_hears_bed_occupation_and_may_handle_it() {
    const NAME: &str =
        "game::native_hooks::bed_occupation_tests::a_mod_hears_bed_occupation_and_may_handle_it";
    if run_fresh_cases(NAME, "HORIZON_BED_OCCUPATION", &["game"]) {
        return;
    }
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("own_bed", Box::new(OwnBed))].into();
    mod_platform::testing::with_mods(mods, || {
        with_game(|game| {
            game.options.dedicated = Some(Vec::new());
            let chunk = std::sync::Arc::new(horizon_client::chunk::Chunk::empty(0, 0));
            game.world.chunks.insert((0, 0), chunk);
            red_bed(game, [5, 64, 5]);
            red_bed(game, [7, 64, 7]);
            game.set_bed_occupied([5, 64, 5], None, true);
            game.set_bed_occupied([7, 64, 7], None, true);
            assert_eq!(occupied(game, [5, 64, 5]).as_deref(), Some("true"));
            assert_eq!(
                occupied(game, [7, 64, 7]).as_deref(),
                Some("false"),
                "a handled bed is left alone"
            );
            let calls = std::mem::take(&mut *CALLS.lock().unwrap());
            let overworld = || "minecraft:overworld".to_owned();
            assert_eq!(
                calls,
                [
                    (overworld(), [5, 64, 5], true),
                    (overworld(), [7, 64, 7], true)
                ]
            );
        });
    });
}
