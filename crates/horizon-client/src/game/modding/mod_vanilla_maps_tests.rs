//! A content mod's potted plant, spawn eggs and mob bucket: the host reads
//! `flower_pot_potted_block`, `spawn_egg_for`, `bucket_entity_type` and `item_bucket_fluid`,
//! and a mob a water bucket picks up and a bucket releases.
use crate::game::{InteractTarget, PlayerMotion, Screen};
use horizon_client::{items::ItemStack, mobs::Mob};
use horizon_core::geometry::Vec3;
use super::api_values::TryIntoApi;
use mod_api::{Host, Identifier};
use std::path::PathBuf;

fn id(text: &str) -> Identifier {
    Identifier::parse(text).unwrap()
}

/// A content mod `maps`: a zombie-template type, two eggs and a bucket item for it, a plant and
/// the pot that holds it.
fn maps_root(scratch: &std::path::Path) -> PathBuf {
    let base = PathBuf::from(std::env::var_os("HORIZON_TEST_RESOURCES").unwrap());
    let dir = scratch.join("maps");
    for (name, text) in [
        (
            "horizon-mod.toml",
            "id = \"maps\"\nname = \"maps\"\nversion = \"1.0\"\napi = \"0.2\"\ncapabilities = [\"registries\"]\nnamespaces = []\n",
        ),
        (
            "data/maps/horizon/entity_type/ghoul.json",
            r#"{"template":"minecraft:zombie"}"#,
        ),
        (
            "data/maps/horizon/item/ghoul_spawn_egg.json",
            r#"{"template":"minecraft:stick"}"#,
        ),
        (
            "data/maps/horizon/item/imp_egg.json",
            r#"{"template":"minecraft:pig_spawn_egg","components":{"minecraft:entity_data":{"id":"maps:imp"}}}"#,
        ),
        (
            "data/maps/horizon/entity_type/imp.json",
            r#"{"template":"minecraft:zombie"}"#,
        ),
        (
            "data/maps/horizon/item/ghoul_bucket.json",
            r#"{"template":"minecraft:stick"}"#,
        ),
        (
            "data/maps/horizon/block/flax.json",
            r#"{"template":"minecraft:poppy"}"#,
        ),
        (
            "data/maps/horizon/block/potted_flax.json",
            r#"{"template":"minecraft:potted_poppy","base_block":"maps:flax","item":false}"#,
        ),
    ] {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let package = horizon_mod_package::Package::read(&dir).unwrap();
    let maps = horizon_client::mod_content::ContentMod {
        id: package.manifest.id.clone(),
        content: horizon_mod_package::content::Content::read(&dir, &package.manifest).unwrap(),
        jars: Vec::new(),
    };
    let inventory =
        horizon_mod_package::enabled::EnabledMods::new([("maps".to_owned(), mod_api::Side::Both)]);
    horizon_client::mod_content::resource_root(
        &base,
        std::path::Path::new(""),
        &[maps],
        &scratch.join("cache"),
        &inventory,
    )
    .unwrap()
}

#[test]
#[ignore = "daily"]
fn a_mods_pot_egg_and_bucket_read_and_work() {
    crate::game::in_own_process(
        "game::mod_vanilla_maps_tests::a_mods_pot_egg_and_bucket_read_and_work",
        a_mods_pot_egg_and_bucket_read_and_work_isolated,
    );
}

fn a_mods_pot_egg_and_bucket_read_and_work_isolated() {
    let scratch = std::env::temp_dir().join(format!("horizon-mod-maps-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    let root = maps_root(&scratch);
    horizon_client::items::register_mod_mob_buckets([[
        "maps:ghoul_bucket".to_owned(),
        "maps:ghoul".to_owned(),
        "minecraft:item.bucket.fill_fish".to_owned(),
        "minecraft:item.bucket.empty_fish".to_owned(),
    ]]);
    let mods: mod_api::Mods = Vec::new().into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        super::native_entity_refs::tests::with_game_at(root, |game| {
            game.options.dedicated = Some(Vec::new());
            game.ui.difficulty = 2;
            game.world.chunks.insert(
                (0, 0),
                std::sync::Arc::new(horizon_client::chunk::Chunk::empty(0, 0)),
            );
            game.player = Some(PlayerMotion::new(game.motion, Vec3::new(0.5, 64.0, 0.5)).unwrap());
            game.screen = Screen::Playing;
            game.selected = 0;
            {
                let host: &dyn Host = game;
                // Flower pots: a mod's potted plant beside vanilla's.
                assert_eq!(
                    host.flower_pot_potted_block(&id("maps:flax")),
                    Some(id("maps:potted_flax"))
                );
                assert_eq!(
                    host.flower_pot_potted_block(&id("minecraft:poppy")),
                    Some(id("minecraft:potted_poppy"))
                );
                assert_eq!(host.flower_pot_potted_block(&id("minecraft:stone")), None);
                // Spawn eggs: the named egg, a declared egg and a vanilla one.
                assert_eq!(
                    host.spawn_egg_for(&id("maps:ghoul")),
                    Some(id("maps:ghoul_spawn_egg"))
                );
                assert_eq!(host.spawn_egg_for(&id("maps:imp")), Some(id("maps:imp_egg")));
                assert_eq!(
                    host.spawn_egg_for(&id("minecraft:pig")),
                    Some(id("minecraft:pig_spawn_egg"))
                );
                assert_eq!(host.spawn_egg_for(&id("minecraft:player")), None);
            }
            let potted = {
                let behaviours = game.res.behaviours();
                let pot = behaviours
                    .table
                    .default_state(behaviours.table.block_by_name("minecraft:flower_pot").unwrap());
                let state = behaviours
                    .potted_flower_state(pot, Some("maps:flax"))
                    .expect("the mod's plant pots");
                behaviours.table.name(state).to_owned()
            };
            assert_eq!(potted, "maps:potted_flax");

            // The bucket: a water bucket picks the mod's mob up with its health, and the
            // bucket holds it.
            let kind = game.res.mob_types().get("maps:ghoul").unwrap().clone();
            let mut ghoul = Mob::new(42, kind, Vec3::new(0.5, 64.0, 2.5), 0.0);
            ghoul.no_ai = true;
            ghoul.health = 3.0;
            game.mobs.clear();
            game.mobs.push(ghoul);
            game.inventory.iter_mut().for_each(|s| *s = None);
            game.inventory[0] = Some(ItemStack::new("minecraft:water_bucket", 1));
            let used = game
                .interact_entity(Some(InteractTarget {
                    id: 42,
                    location: [0.0, 1.0, 0.0],
                }))
                .unwrap();
            assert!(used);
            assert!(game.mobs.iter().all(|m| m.id != 42 || m.removed), "picked up");
            let bucket = game.inventory[0].clone().expect("the filled bucket");
            assert_eq!(&*bucket.item, "maps:ghoul_bucket");
            {
                let host: &dyn Host = game;
                let api: mod_api::ItemStack = bucket.clone().try_into_api().unwrap();
                assert_eq!(host.bucket_entity_type(&api), Some(id("maps:ghoul")));
                // `BucketItem.content`: a mob bucket holds water, the mod's too.
                let fluid = |item: &str| {
                    let stack: mod_api::ItemStack = ItemStack::new(item, 1).try_into_api().unwrap();
                    host.item_bucket_fluid(&stack)
                };
                for (item, holds) in [
                    ("maps:ghoul_bucket", Some("minecraft:water")),
                    ("minecraft:bucket", Some("minecraft:empty")),
                    ("minecraft:water_bucket", Some("minecraft:water")),
                    ("minecraft:lava_bucket", Some("minecraft:lava")),
                    ("minecraft:cod_bucket", Some("minecraft:water")),
                    ("minecraft:sulfur_cube_bucket", Some("minecraft:empty")),
                    ("minecraft:powder_snow_bucket", None),
                    ("minecraft:stick", None),
                ] {
                    let holds = holds.map(|id| host.fluid_key(id).expect("a registered fluid"));
                    assert_eq!(fluid(item), holds, "{item}");
                }
            }

            // Emptied, it releases a ghoul with that health.
            game.mobs.clear();
            assert!(game.empty_bucket_contents((4, 100, 4), &bucket).unwrap());
            let released: Vec<_> = game
                .mobs
                .iter()
                .filter(|m| m.kind.id == "maps:ghoul")
                .collect();
            assert_eq!(released.len(), 1);
            assert_eq!(released[0].health, 3.0);
        });
    });
    let _ = std::fs::remove_dir_all(&scratch);
}
