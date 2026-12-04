//! Behaviour tests for the world, fluid and bucket hooks Horizon answers from NeoForge's block,
//! level and entity extensions: a test mod listens through the real route, the engine runs its
//! own code path, and each test asserts what the engine did with the answer (a cancelled action
//! did not happen).
use super::Game;
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::{chunk::Chunk, items::ItemStack, motion::PlayerMotion};
use horizon_core::{
    geometry::Vec3,
    position::{BlockPos, ChunkPos},
};
use mod_api::{Flow, Hooks, LevelHost};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

/// What a listener heard, and whether it cancels what it hears.
#[derive(Clone, Default)]
struct Probe {
    heard: Arc<Mutex<Vec<String>>>,
    cancel: Arc<AtomicBool>,
    /// Only a line starting with this is cancelled ("" for every hook).
    only: Arc<Mutex<&'static str>>,
}

impl Probe {
    fn say(&self, line: impl Into<String>) -> Flow {
        let line = line.into();
        let hit =
            self.cancel.load(Ordering::Relaxed) && line.starts_with(*self.only.lock().unwrap());
        self.heard.lock().unwrap().push(line);
        if hit { Flow::Cancel } else { Flow::Continue }
    }
    fn cancels(&self, on: bool) {
        *self.only.lock().unwrap() = "";
        self.cancel.store(on, Ordering::Relaxed);
    }
    fn cancels_only(&self, prefix: &'static str) {
        *self.only.lock().unwrap() = prefix;
        self.cancel.store(true, Ordering::Relaxed);
    }
    fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.heard.lock().unwrap())
    }
}

struct Listener(Probe);

#[mod_api::__subscriptions]
impl Hooks for Listener {
    fn fluid_place_block(
        &self,
        _: &dyn LevelHost,
        event: &mut mod_api::FluidPlaceBlockEvent,
    ) -> Flow {
        self.0
            .say(format!("fluid_place {:?} {:?}", event.pos, event.liquid_pos))
    }
    fn fluid_level_change(
        &self,
        _: &dyn LevelHost,
        event: &mut mod_api::FluidLevelChangeEvent<'_>,
    ) -> Flow {
        self.0.say(format!(
            "fluid_level {:?} {} {} {}",
            event.pos, event.fluid, event.from, event.to
        ))
    }
    fn fill_bucket(
        &self,
        _: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::FillBucketEvent<'_>,
    ) -> Flow {
        self.0.say(format!("fill_bucket {:?}", event.pos))
    }
    fn bucket_empty(
        &self,
        _: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::BucketEmptyEvent<'_>,
    ) -> Flow {
        self.0
            .say(format!("bucket_empty {:?} {}", event.pos, event.fluid))
    }
    fn player_bucket_entity(
        &self,
        _: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::PlayerBucketEntityEvent<'_>,
    ) {
        self.0.say(format!(
            "bucket_entity {} {} {}",
            event.name, event.entity_id, event.entity
        ));
    }
    fn world_border_bounds_change_finish(
        &self,
        _: &mut dyn mod_api::ServerHost,
        _: &mut mod_api::WorldBorderBoundsChangeFinishEvent,
    ) {
        self.0.say("border_finished");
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
            game.options.dedicated = Some(Vec::new());
            let scratch = std::env::temp_dir().join(format!(
                "horizon-coverage-world-{}-{:?}",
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
            test(game, &probe);
            std::fs::remove_dir_all(scratch).ok();
        })
    });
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

#[test]
#[ignore = "daily"]
fn a_mod_cancels_lava_turning_to_obsidian_beside_water() {
    with_probe(|game, probe| {
        command(game, "setblock 5 64 5 minecraft:water");
        probe.cancels(true);
        command(game, "setblock 6 64 5 minecraft:lava");
        // The cancelled conversion leaves the lava a lava source.
        assert_eq!(block_at(game, [6, 64, 5]), "minecraft:lava");
        let heard = probe.take();
        assert!(
            heard.iter().any(|line| line.starts_with("fluid_place ")),
            "{heard:?}"
        );
        // Uncancelled, lava next to water is obsidian: vanilla's own result.
        command(game, "setblock 6 64 5 minecraft:air");
        probe.cancels(false);
        command(game, "setblock 6 64 5 minecraft:lava");
        assert_eq!(block_at(game, [6, 64, 5]), "minecraft:obsidian");
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_cancels_a_flowing_fluid_changing_level() {
    with_probe(|game, probe| {
        command(game, "fill 0 63 0 15 63 15 minecraft:stone");
        // A lone flowing cell with nothing feeding it drains on its tick.
        command(game, "setblock 5 64 5 minecraft:water[level=7]");
        let tick = |game: &mut Game<'_>| {
            game.with_level(|b, level, ticks| {
                b.scheduled_fluid_tick(level, ticks, BlockPos::new(5, 64, 5))
            })
        };
        probe.cancels_only("fluid_level");
        tick(game);
        assert_eq!(block_at(game, [5, 64, 5]), "minecraft:water");
        let heard = probe.take();
        assert!(
            heard.iter().any(|line| line.starts_with("fluid_level ")),
            "{heard:?}"
        );
        probe.cancels(false);
        tick(game);
        assert_eq!(block_at(game, [5, 64, 5]), "minecraft:air");
    });
}

/// The hit the guest's bucket click names, on top of the block at `pos`.
fn click_on_top_of(pos: [i32; 3]) -> crate::game::hit::Hit {
    crate::game::hit::Hit {
        inside: false,
        pos,
        face: [0, 1, 0],
        point: [f64::from(pos[0]) + 0.5, f64::from(pos[1]) + 1.0, f64::from(pos[2]) + 0.5],
    }
}

fn held(game: &Game<'_>) -> String {
    game.held()
        .map_or("none".to_owned(), |stack| stack.item.to_string())
}

#[test]
#[ignore = "daily"]
fn a_mod_cancels_a_player_filling_a_bucket() {
    with_probe(|game, probe| {
        command(game, "gamemode survival");
        command(game, "setblock 5 64 5 minecraft:water");
        *game.held_mut() = Some(ItemStack::new("minecraft:bucket", 1));
        let hit = crate::game::hit::Hit {
            inside: true,
            ..click_on_top_of([5, 64, 5])
        };
        game.forced_hit = Some(hit);
        probe.cancels(true);
        game.use_hand(Some(&hit)).unwrap();
        assert_eq!(probe.take(), ["fill_bucket [5, 64, 5]"]);
        assert_eq!(block_at(game, [5, 64, 5]), "minecraft:water");
        assert_eq!(held(game), "minecraft:bucket");
        // Uncancelled, the bucket takes the water.
        probe.cancels(false);
        game.use_hand(Some(&hit)).unwrap();
        assert_eq!(block_at(game, [5, 64, 5]), "minecraft:air");
        assert_eq!(held(game), "minecraft:water_bucket");
    });
}

/// A guest of this server whose bucket click the engine runs: the game's own player is never
/// asked `bucket_empty`.
fn as_a_guest(game: &mut Game<'_>) {
    command(game, "gamemode survival");
    game.lan_acting_uuid = Some(7);
    game.lan_acting_name = Some("Pourer".to_string());
    command(game, "fill 0 63 0 15 63 15 minecraft:stone");
    *game.held_mut() = Some(ItemStack::new("minecraft:water_bucket", 1));
    game.forced_hit = Some(click_on_top_of([5, 63, 5]));
}

#[test]
#[ignore = "daily"]
fn a_mod_cancels_a_guest_emptying_a_bucket() {
    with_probe(|game, probe| {
        as_a_guest(game);
        let hit = click_on_top_of([5, 63, 5]);
        probe.cancels_only("bucket_empty");
        game.use_hand(Some(&hit)).unwrap();
        // The mod heard the click and then the pour, which it refused: the bucket stays full.
        assert_eq!(
            probe.take(),
            ["fill_bucket [5, 64, 5]", "bucket_empty [5, 64, 5] minecraft:water"]
        );
        assert_eq!(block_at(game, [5, 64, 5]), "minecraft:air");
        assert_eq!(held(game), "minecraft:water_bucket");
        probe.cancels(false);
        game.use_hand(Some(&hit)).unwrap();
        assert_eq!(block_at(game, [5, 64, 5]), "minecraft:water");
        assert_eq!(held(game), "minecraft:bucket");
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_cancels_a_guests_bucket_click_before_the_pour() {
    with_probe(|game, probe| {
        as_a_guest(game);
        let hit = click_on_top_of([5, 63, 5]);
        // fill_bucket is asked first, and a cancel there stops the click before bucket_empty.
        probe.cancels_only("fill_bucket");
        game.use_hand(Some(&hit)).unwrap();
        assert_eq!(probe.take(), ["fill_bucket [5, 64, 5]"]);
        assert_eq!(block_at(game, [5, 64, 5]), "minecraft:air");
        assert_eq!(held(game), "minecraft:water_bucket");
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_hears_a_player_catch_a_fish_in_a_bucket() {
    use horizon_client::mobs::Mob;
    with_probe(|game, probe| {
        command(game, "gamemode survival");
        game.lan_acting_uuid = Some(7);
        game.lan_acting_name = Some("Angler".to_string());
        let kind = game.res.mob_types().get("minecraft:cod").unwrap().clone();
        game.mobs
            .push(Mob::new(7, kind, Vec3::new(2.5, 64.0, 2.5), 0.0));
        *game.held_mut() = Some(ItemStack::new("minecraft:water_bucket", 1));
        let target = Some(crate::game::InteractTarget {
            id: 7,
            location: [0.0, 0.0, 0.0],
        });
        assert!(game.interact_mob(target).unwrap());
        // The fish left the world and the bucket in hand holds it, before the mod is told.
        assert!(game.mobs[0].removed);
        assert_eq!(held(game), "minecraft:cod_bucket");
        assert_eq!(probe.take(), ["bucket_entity Angler 7 minecraft:cod"]);
    });
}

/// Chunk (100, 100): far from the spawn, so only its ticket keeps it.
const FAR_CHUNK: [i32; 2] = [100, 100];
static LIFECYCLE: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Lifecycle;

#[mod_api::__subscriptions]
impl Hooks for Lifecycle {
    fn chunk_load(&self, _: &mut dyn mod_api::ServerHost, event: &mut mod_api::ChunkLoadEvent<'_>) {
        if event.chunk == FAR_CHUNK {
            LIFECYCLE
                .lock()
                .unwrap()
                .push(format!("load {} new={}", event.dimension, event.new));
        }
    }
    fn chunk_unload(
        &self,
        _: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::ChunkUnloadEvent<'_>,
    ) {
        if event.chunk == FAR_CHUNK {
            LIFECYCLE
                .lock()
                .unwrap()
                .push(format!("unload {}", event.dimension));
        }
    }
    fn level_save(&self, _: &mut dyn mod_api::ServerHost, event: &mut mod_api::LevelSaveEvent<'_>) {
        LIFECYCLE
            .lock()
            .unwrap()
            .push(format!("save {}", event.dimension));
    }
}

fn lifecycle() -> Vec<String> {
    std::mem::take(&mut *LIFECYCLE.lock().unwrap())
}

/// Runs the game's streaming until the far chunk is resident (`true`) or gone.
fn pump_far_chunk(game: &mut Game<'_>, resident: bool) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    while game.world.chunks.contains_key(&(FAR_CHUNK[0], FAR_CHUNK[1])) != resident
        || game.streaming.busy()
    {
        assert!(std::time::Instant::now() < deadline, "the chunk did not change");
        game.streaming.wait(std::time::Duration::from_millis(5));
        game.update_world();
    }
}

#[test]
#[ignore = "daily"]
fn a_mod_hears_a_chunk_load_unload_and_a_level_save_in_a_real_world() {
    use crate::game::native_entity_refs::tests::{run_fresh_cases, with_game_at};
    if run_fresh_cases(
        "game::neoforge_coverage_world_tests::a_mod_hears_a_chunk_load_unload_and_a_level_save_in_a_real_world",
        "HORIZON_COVERAGE_WORLD_CHILD",
        &["game"],
    ) {
        return;
    }
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("coverage", Box::new(Lifecycle))].into();
    mod_platform::__private::install(mods.clone());
    crate::game::api_values::install_parts(&mods).unwrap();
    let base = std::path::PathBuf::from(std::env::var_os("HORIZON_TEST_RESOURCES").unwrap());
    let root = crate::game::mods::content_root(&base, &Default::default())
        .unwrap()
        .prepared()
        .to_path_buf();
    let saves = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("coverage-world-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&saves);
    with_game_at(root, |game| {
        let rules = Arc::new(horizon_client::gamerules::RuleRegistry::vanilla());
        let options = horizon_client::title::WorldOptions {
            world_type: horizon_client::save::WorldPreset::Flat,
            rules: horizon_client::gamerules::GameRules::with_registry(rules.clone(), &[]),
            ..Default::default()
        };
        let mut request = crate::game::world_loading::WorldRequest::new(
            "coverageworld",
            Some("coverageworld"),
            Some(1),
            true,
            Some(&options),
            rules,
        )
        .unwrap();
        request.save_root = saves.clone();
        game.load_world(request).unwrap();
        game.set_allow_commands(true);
        lifecycle();

        // A chunk the world generates comes in as new.
        command(game, "forceload add 1600 1600");
        pump_far_chunk(game, true);
        game.update_world();
        assert_eq!(lifecycle(), ["load minecraft:overworld new=true"]);

        // A save of the level is told once for the level, after its chunks were written.
        command(game, "setblock 1601 100 1601 minecraft:stone");
        game.tick_world(true).unwrap();
        game.save_all_reply();
        let saved = lifecycle();
        assert!(
            saved.iter().any(|line| line == "save minecraft:overworld"),
            "{saved:?}"
        );

        // Letting it go tells the unload, and it saved the edit first.
        command(game, "forceload remove 1600 1600");
        pump_far_chunk(game, false);
        let unloaded = lifecycle();
        assert!(
            unloaded.iter().any(|line| line == "unload minecraft:overworld"),
            "{unloaded:?}"
        );

        // Coming back, it is read from the save: not new, and the edit is there.
        command(game, "forceload add 1600 1600");
        pump_far_chunk(game, true);
        game.update_world();
        assert_eq!(lifecycle(), ["load minecraft:overworld new=false"]);
        assert_eq!(block_at(game, [1601, 100, 1601]), "minecraft:stone");
    });
    let _ = std::fs::remove_dir_all(&saves);
}

static CLIENT_LEVELS: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct ClientLevels;

#[mod_api::__subscriptions]
impl Hooks for ClientLevels {
    fn client_level_load(
        &self,
        _: &mut dyn mod_api::ClientHost,
        event: &mut mod_api::ClientLevelLoadEvent<'_>,
    ) {
        CLIENT_LEVELS
            .lock()
            .unwrap()
            .push(format!("load {}", event.dimension));
    }
    fn client_level_unload(
        &self,
        _: &mut dyn mod_api::ClientHost,
        event: &mut mod_api::ClientLevelUnloadEvent<'_>,
    ) {
        CLIENT_LEVELS
            .lock()
            .unwrap()
            .push(format!("unload {}", event.dimension));
    }
}

fn spawn_in(dimension: &str) -> horizon_protocol::packets::play::SpawnInfo {
    horizon_protocol::packets::play::SpawnInfo {
        dimension_type: 0,
        dimension: dimension.into(),
        seed: 0,
        game_type: 1,
        previous_game_type: None,
        debug: false,
        flat: true,
        last_death: None,
        portal_cooldown: 0,
        sea_level: 63,
    }
}

#[test]
#[ignore = "daily"]
fn a_client_tells_its_levels_made_replaced_and_left() {
    use crate::game::execution_role::ExecutionRole;
    use crate::game::native_entity_refs::tests::{run_fresh_cases, with_game_role};
    if run_fresh_cases(
        "game::neoforge_coverage_world_tests::a_client_tells_its_levels_made_replaced_and_left",
        "HORIZON_COVERAGE_CLIENT_LEVELS_CHILD",
        &["game"],
    ) {
        return;
    }
    let mods: mod_api::Mods =
        vec![mod_api::ModEntry::new("coverage", Box::new(ClientLevels))].into();
    mod_platform::testing::with_mods(mods, || {
        let base = std::path::PathBuf::from(std::env::var_os("HORIZON_TEST_RESOURCES").unwrap());
        let root = crate::game::mods::content_root(&base, &Default::default())
            .unwrap()
            .prepared()
            .to_path_buf();
        with_game_role(root, ExecutionRole::Client, |game| {
            game.native_lifecycle = crate::game::native_lifecycle::NativeLifecycle::default();
            let (client, _server) = horizon_protocol::connection::Pipe::pair();
            game.connect_local(client, "LevelProbe").unwrap();
            CLIENT_LEVELS.lock().unwrap().clear();
            let reason = horizon_client::level_loading::Reason::Other;
            // Joining makes the client's level.
            game.enter_remote_dimension(&spawn_in("minecraft:overworld"), false, reason);
            game.remote.as_mut().unwrap().logged_in = true;
            let told = |_: &Game<'_>| std::mem::take(&mut *CLIENT_LEVELS.lock().unwrap());
            assert_eq!(told(game), ["load minecraft:overworld"]);
            // Changing dimension: the new level is told before the old one goes.
            game.enter_remote_dimension(&spawn_in("minecraft:the_nether"), false, reason);
            assert_eq!(
                told(game),
                ["load minecraft:the_nether", "unload minecraft:overworld"]
            );
            // Leaving the server drops the level in place.
            game.leave_server(None).unwrap();
            assert_eq!(told(game), ["unload minecraft:the_nether"]);
        });
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_hears_a_timed_world_border_change_finish_once_at_its_final_size() {
    with_probe(|game, probe| {
        command(game, "worldborder set 100 1");
        assert_ne!(game.border.size(), 100.0);
        let mut told_at_size = Vec::new();
        for _ in 0..40 {
            game.tick_worldborder();
            for _ in probe.take() {
                told_at_size.push(game.border.size());
            }
        }
        // Told once, on the tick the final size was applied.
        assert_eq!(told_at_size, [100.0]);
    });
}
