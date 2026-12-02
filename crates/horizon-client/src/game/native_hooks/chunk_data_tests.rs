#![cfg(test)]
//! `chunk_data_save` and `chunk_data_load` (NeoForge's `ChunkDataEvent`) through a real game: a mod
//! writes a namespaced key when a chunk is saved on unload, and reads it back when the chunk comes
//! back from its save; a key without a namespace is not kept.
use crate::game::native_entity_refs::tests::{run_fresh_cases, with_game_at};
use crate::game::world_loading::WorldRequest;
use horizon_core::nbt::Tag;
use mod_api::{ChunkDataLoadEvent, ChunkDataSaveEvent, Hooks, ServerHost};
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Chunk (100, 100): far from the spawn, so only its ticket keeps it.
const CHUNK: (i32, i32) = (100, 100);

/// What the load hook saw for `CHUNK`: the mod's key, and whether the bare key came back.
static LOADED: Mutex<Vec<(Option<Tag>, bool)>> = Mutex::new(Vec::new());
/// How many times the save hook saw `CHUNK` already carrying the mod's key.
static SAVES_WITH_KEY: Mutex<u32> = Mutex::new(0);

struct Probe;
#[mod_api::__subscriptions]
impl Hooks for Probe {
    fn chunk_data_save(&self, _: &mut dyn ServerHost, event: &mut ChunkDataSaveEvent<'_>) {
        if (event.chunk[0], event.chunk[1]) != CHUNK {
            return;
        }
        if event.data.contains_key(&"chunk_probe:mark".into()) {
            *SAVES_WITH_KEY.lock().unwrap() += 1;
        }
        event.data.insert("chunk_probe:mark".into(), Tag::Int(7));
        event.data.insert("bare".into(), Tag::Int(1));
    }
    fn chunk_data_load(&self, _: &mut dyn ServerHost, event: &mut ChunkDataLoadEvent<'_>) {
        if (event.chunk[0], event.chunk[1]) == CHUNK {
            LOADED.lock().unwrap().push((
                event.data.get(&"chunk_probe:mark".into()).cloned(),
                event.data.contains_key(&"bare".into()),
            ));
        }
    }
}

fn request(world: &Path) -> WorldRequest {
    let rules = std::sync::Arc::new(horizon_client::gamerules::RuleRegistry::vanilla());
    let options = horizon_client::title::WorldOptions {
        world_type: horizon_client::save::WorldPreset::Flat,
        rules: horizon_client::gamerules::GameRules::with_registry(rules.clone(), &[]),
        ..Default::default()
    };
    let mut request = WorldRequest::new(
        "chunkdata",
        Some("chunkdata"),
        Some(1),
        true,
        Some(&options),
        rules,
    )
    .unwrap();
    request.save_root = world.to_owned();
    request
}

/// Runs the game's streaming until chunk `CHUNK` is resident (`true`) or gone.
fn pump_until(game: &mut crate::game::Game<'_>, resident: bool) {
    let deadline = Instant::now() + Duration::from_secs(120);
    while game.world.chunks.contains_key(&CHUNK) != resident || game.streaming.busy() {
        assert!(Instant::now() < deadline, "chunk {CHUNK:?} did not change");
        game.streaming.wait(Duration::from_millis(5));
        game.update_world();
    }
}

#[test]
#[ignore = "daily"]
fn a_mods_chunk_key_is_saved_and_read_back() {
    if run_fresh_cases(
        "game::native_hooks::chunk_data_tests::a_mods_chunk_key_is_saved_and_read_back",
        "HORIZON_CHUNK_DATA_CHILD",
        &["game"],
    ) {
        return;
    }
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("chunk_probe", Box::new(Probe))].into();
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
        .join(format!("chunk-data-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&saves);

    with_game_at(root, |game| {
        game.load_world(request(&saves)).unwrap();
        game.set_allow_commands(true);
        assert!(game.run_command("forceload add 1600 1600"));
        pump_until(game, true);
        // A fresh chunk is generated, not read: no load call.
        assert!(
            LOADED.lock().unwrap().is_empty(),
            "told of a generated chunk"
        );
        // Modified so the unload saves it.
        assert!(game.run_command("setblock 1601 100 1601 minecraft:stone"));
        game.tick_world(true).unwrap();

        assert!(game.run_command("forceload remove 1600 1600"));
        pump_until(game, false);
        assert_eq!(*SAVES_WITH_KEY.lock().unwrap(), 0);

        assert!(game.run_command("forceload add 1600 1600"));
        pump_until(game, true);
        // The mods hear of a chunk that came in on the next world update.
        game.update_world();
        assert_eq!(
            std::mem::take(&mut *LOADED.lock().unwrap()),
            vec![(Some(Tag::Int(7)), false)],
            "the namespaced key came back, the bare one did not"
        );

        // Saved again: the save hook sees the key it loaded with.
        assert!(game.run_command("setblock 1602 100 1602 minecraft:stone"));
        game.tick_world(true).unwrap();
        assert!(game.run_command("forceload remove 1600 1600"));
        pump_until(game, false);
        assert_eq!(*SAVES_WITH_KEY.lock().unwrap(), 1);
    });
    let _ = std::fs::remove_dir_all(&saves);
}
