//! A mod's spawn eggs spawn the mod's mobs: an egg named `<ns>:<type>_spawn_egg` and an egg
//! declared over a vanilla egg with a `minecraft:entity_data` component.
use crate::game::Hit;
use horizon_client::items::ItemStack;
use horizon_client::mobs::Species;
use std::path::PathBuf;

/// A content mod `eggs` with a creeper-template type and two eggs for it.
fn egg_root(scratch: &std::path::Path) -> PathBuf {
    let base = PathBuf::from(std::env::var_os("HORIZON_TEST_RESOURCES").unwrap());
    let dir = scratch.join("eggs");
    for (name, text) in [
        (
            "horizon-mod.toml",
            "id = \"eggs\"\nname = \"eggs\"\nversion = \"1.0\"\napi = \"0.2\"\ncapabilities = [\"registries\"]\nnamespaces = []\n",
        ),
        (
            "data/eggs/horizon/entity_type/jungle_creeper.json",
            r#"{"template":"minecraft:creeper","dimensions":{"width":0.7,"height":1.9}}"#,
        ),
        (
            "data/eggs/horizon/item/jungle_creeper_spawn_egg.json",
            r#"{"template":"minecraft:stick"}"#,
        ),
        (
            "data/eggs/horizon/item/blob.json",
            r#"{"template":"minecraft:pig_spawn_egg","components":{"minecraft:entity_data":{"id":"eggs:jungle_creeper"}}}"#,
        ),
    ] {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let package = horizon_mod_package::Package::read(&dir).unwrap();
    let eggs = horizon_client::mod_content::ContentMod {
        id: package.manifest.id.clone(),
        content: horizon_mod_package::content::Content::read(&dir, &package.manifest).unwrap(),
        jars: Vec::new(),
    };
    let inventory =
        horizon_mod_package::enabled::EnabledMods::new([("eggs".to_owned(), mod_api::Side::Both)]);
    horizon_client::mod_content::resource_root(
        &base,
        std::path::Path::new(""),
        &[eggs],
        &scratch.join("cache"),
        &inventory,
    )
    .unwrap()
}

#[test]
#[ignore = "daily"]
fn a_mods_spawn_egg_spawns_the_mods_mob() {
    crate::game::in_own_process(
        "game::mod_spawn_egg_tests::a_mods_spawn_egg_spawns_the_mods_mob",
        a_mods_spawn_egg_spawns_the_mods_mob_isolated,
    );
}

fn a_mods_spawn_egg_spawns_the_mods_mob_isolated() {
    let scratch = std::env::temp_dir().join(format!("horizon-mod-egg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    let root = egg_root(&scratch);
    let mods: mod_api::Mods = Vec::new().into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        super::native_entity_refs::tests::with_game_at(root, |game| {
            game.options.dedicated = Some(Vec::new());
            // a creeper is not spawned in peaceful.
            game.ui.difficulty = 2;
            game.world.chunks.insert(
                (0, 0),
                std::sync::Arc::new(horizon_client::chunk::Chunk::empty(0, 0)),
            );
            let stone = game
                .pack
                .assets
                .registry
                .default_state("minecraft:stone")
                .unwrap();
            game.world.set(4, 99, 4, stone).unwrap();
            for item in ["eggs:jungle_creeper_spawn_egg", "eggs:blob"] {
                assert!(game.is_spawn_egg(item), "{item}");
                let stack = ItemStack::new(item, 1);
                assert_eq!(game.spawn_egg_type(&stack), "eggs:jungle_creeper");
                *game.held_mut() = Some(stack.clone());
                game.tick_hit.set(Some(Some(Hit {
                    pos: [4, 99, 4],
                    face: [0, 1, 0],
                    point: [4.5, 100.0, 4.5],
                    inside: false,
                })));
                assert!(game.use_spawn_egg(&stack).unwrap(), "{item}");
            }
            let creepers: Vec<_> = game
                .mobs
                .iter()
                .filter(|m| m.kind.id == "eggs:jungle_creeper")
                .collect();
            assert_eq!(creepers.len(), 2);
            assert_eq!(creepers[0].species(), Species::Creeper);
            assert_eq!(
                (creepers[0].kind.width, creepers[0].kind.height),
                (0.7, 1.9)
            );
        });
    });
    let _ = std::fs::remove_dir_all(&scratch);
}
