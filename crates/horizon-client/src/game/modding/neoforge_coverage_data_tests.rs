//! Behaviour tests for the "data and other" units of
//! `docs/design/mod-api/test-packages/data-and-other.md`: a test mod listens through the real
//! route, the engine runs its own code path, and each test asserts what the engine did with the
//! answer (a cancelled action did not happen).
use super::Game;
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::{chunk::Chunk, motion::PlayerMotion};
use horizon_core::{
    geometry::Vec3,
    position::{BlockPos, ChunkPos},
};
use mod_api::{Flow, Hooks, ServerHost};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

/// What a listener heard, and whether it cancels what it hears.
#[derive(Clone, Default)]
struct Probe {
    heard: Arc<Mutex<Vec<String>>>,
    cancel: Arc<AtomicBool>,
}

impl Probe {
    fn say(&self, line: impl Into<String>) -> Flow {
        self.heard.lock().unwrap().push(line.into());
        if self.cancel.load(Ordering::Relaxed) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn cancels(&self, on: bool) {
        self.cancel.store(on, Ordering::Relaxed);
    }
    fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.heard.lock().unwrap())
    }
}

struct Listener(Probe);

#[mod_api::__subscriptions]
impl Hooks for Listener {
    fn difficulty_changed(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::DifficultyChangedEvent<'_>,
    ) {
        self.0
            .say(format!("difficulty {} {}", event.from, event.to));
    }
    fn thunder_change(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::ThunderChangeEvent<'_>,
    ) -> Flow {
        self.0.say(format!("thunder {}", event.thundering))
    }
    fn tnt_primed(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::TntPrimedEvent,
    ) -> Flow {
        self.0.say(format!("tnt {:?}", event.pos))
    }
    fn leaves_decay(
        &self,
        _: &dyn mod_api::LevelHost,
        event: &mut mod_api::LeavesDecayEvent,
    ) -> Flow {
        self.0.say(format!("leaves {:?}", event.pos))
    }
    fn moisture_change(
        &self,
        _: &dyn mod_api::LevelHost,
        event: &mut mod_api::MoistureChangeEvent,
    ) -> Flow {
        self.0
            .say(format!("moisture {:?} {} {}", event.pos, event.from, event.to))
    }
    fn sponge_absorb(&self, _: &dyn mod_api::LevelHost, event: &mut mod_api::SpongeAbsorbEvent) {
        self.0.say(format!("sponge {:?}", event.pos));
    }
}

fn with_probe(test: impl FnOnce(&mut Game<'_>, &Probe)) {
    let probe = Probe::default();
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new(
        "coverage",
        Box::new(Listener(probe.clone())),
    )]
    .into();
    crate::game::api_values::install_parts(&mods).unwrap();
    mod_platform::testing::with_mods(mods, || {
        with_game(|game| {
            let scratch = std::env::temp_dir().join(format!(
                "horizon-coverage-data-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            std::fs::create_dir_all(&scratch).unwrap();
            game.world_root = scratch.clone();
            game.player = Some(PlayerMotion::new(game.motion, Vec3::new(8.5, 64.0, 12.5)).unwrap());
            game.build_registries();
            game.set_allow_commands(true);
            game.world
                .chunks
                .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
            game.block_ticks
                .add_empty_chunk(ChunkPos::new(0, 0))
                .unwrap();
            test(game, probe_ref(&probe));
            std::fs::remove_dir_all(scratch).ok();
        })
    });
}

fn probe_ref(probe: &Probe) -> &Probe {
    probe
}

fn command(game: &mut Game<'_>, line: &str) {
    assert!(game.run_command(line), "{line}");
}

fn block_at(game: &Game<'_>, pos: [i32; 3]) -> String {
    let state = game.world.block(pos[0], pos[1], pos[2]);
    game.pack
        .assets
        .registry
        .state(state)
        .unwrap()
        .name
        .to_string()
}

fn random_tick(game: &mut Game<'_>, pos: BlockPos) {
    game.with_level(|b, level, ticks| b.random_tick(level, ticks, pos));
}

#[test]
#[ignore = "daily"]
fn a_mod_hears_the_difficulty_change_and_not_a_repeat() {
    with_probe(|game, probe| {
        command(game, "difficulty hard");
        assert_eq!(game.ui.difficulty, 3);
        let heard = probe.take();
        assert_eq!(heard.len(), 1, "{heard:?}");
        assert!(heard[0].ends_with(" hard"), "{heard:?}");
        // The same difficulty again is no change: nobody is told.
        game.run_command("difficulty hard");
        assert!(probe.take().is_empty());
        command(game, "difficulty easy");
        assert_eq!(game.ui.difficulty, 1);
        assert_eq!(probe.take(), ["difficulty hard easy"]);
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_cancels_a_thunder_change_and_the_sky_stays_clear() {
    with_probe(|game, probe| {
        probe.cancels(true);
        command(game, "weather thunder");
        assert!(probe.take().iter().any(|line| line == "thunder true"));
        assert!(!game.world.weather.thundering, "a cancelled change keeps the old state");
        probe.cancels(false);
        command(game, "weather thunder");
        assert!(game.world.weather.thundering);
        assert!(probe.take().iter().any(|line| line == "thunder true"));
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_cancels_tnt_being_primed_by_a_redstone_signal() {
    with_probe(|game, probe| {
        command(game, "setblock 5 64 5 minecraft:tnt");
        probe.cancels(true);
        command(game, "setblock 6 64 5 minecraft:redstone_block");
        assert_eq!(probe.take(), ["tnt [5, 64, 5]"]);
        assert_eq!(block_at(game, [5, 64, 5]), "minecraft:tnt");
        assert!(game.tnts.is_empty(), "a cancelled prime lights no fuse");
        // Powered again with no cancel: the block turns into a primed entity.
        command(game, "setblock 6 64 5 minecraft:air");
        probe.cancels(false);
        command(game, "setblock 6 64 5 minecraft:redstone_block");
        assert_eq!(probe.take().len(), 1);
        assert_eq!(block_at(game, [5, 64, 5]), "minecraft:air");
        assert_eq!(game.tnts.len(), 1);
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_cancels_leaves_decaying_at_distance_seven() {
    with_probe(|game, probe| {
        let leaves = "setblock 3 64 3 minecraft:oak_leaves[distance=7,persistent=false]";
        command(game, leaves);
        probe.cancels(true);
        random_tick(game, BlockPos::new(3, 64, 3));
        assert_eq!(probe.take(), ["leaves BlockPos { x: 3, y: 64, z: 3 }"]);
        assert_eq!(block_at(game, [3, 64, 3]), "minecraft:oak_leaves");
        probe.cancels(false);
        random_tick(game, BlockPos::new(3, 64, 3));
        assert_eq!(probe.take().len(), 1);
        assert_eq!(block_at(game, [3, 64, 3]), "minecraft:air");
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_cancels_farmland_drying_one_step() {
    with_probe(|game, probe| {
        command(game, "setblock 4 64 4 minecraft:farmland[moisture=3]");
        let moisture = |game: &Game<'_>| {
            let state = game.world.block(4, 64, 4);
            game.pack.assets.registry.state(state).unwrap().properties["moisture"].to_string()
        };
        probe.cancels(true);
        random_tick(game, BlockPos::new(4, 64, 4));
        assert_eq!(
            probe.take(),
            ["moisture BlockPos { x: 4, y: 64, z: 4 } 3 2"]
        );
        assert_eq!(moisture(game), "3");
        probe.cancels(false);
        random_tick(game, BlockPos::new(4, 64, 4));
        assert_eq!(probe.take().len(), 1);
        assert_eq!(moisture(game), "2");
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_hears_a_sponge_absorb_water_and_the_sponge_turns_wet() {
    with_probe(|game, probe| {
        command(game, "setblock 3 64 3 minecraft:water");
        command(game, "setblock 4 64 3 minecraft:sponge");
        assert_eq!(probe.take(), ["sponge BlockPos { x: 4, y: 64, z: 3 }"]);
        assert_eq!(block_at(game, [4, 64, 3]), "minecraft:wet_sponge");
        assert_eq!(block_at(game, [3, 64, 3]), "minecraft:air");
        // A sponge with no water near is left dry and nobody hears.
        command(game, "setblock 12 64 3 minecraft:sponge");
        assert!(probe.take().is_empty());
        assert_eq!(block_at(game, [12, 64, 3]), "minecraft:sponge");
    });
}
