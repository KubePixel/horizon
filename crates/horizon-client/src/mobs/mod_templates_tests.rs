//! A content mod's living types over the creeper, enderman and drowned templates: the vanilla
//! species and brain under the mod's id, the template's hit box unless `dimensions` replace
//! it, `category`, and `neoforge:swim_speed`.
use crate::mobs::{MobTypes, Species};
use horizon_mod_package::{Package, content::Content, enabled::EnabledMods};
use mod_api::Side;
use std::path::PathBuf;

fn with_types(files: &[(&str, &str)], run: impl FnOnce(&MobTypes)) {
    let Some(base) = std::env::var_os("HORIZON_TEST_RESOURCES").map(PathBuf::from) else {
        eprintln!("skipped: no prepared resources for mod templates");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bird.hmod");
    let manifest = "id = \"bird\"\nname = \"Bird\"\nversion = \"1.0\"\napi = \"0.2\"\nside = \"both\"\ncapabilities = [\"registries\"]\n";
    let files: Vec<(String, &[u8])> = files
        .iter()
        .map(|(n, t)| {
            (
                format!("data/bird/horizon/entity_type/{n}.json"),
                t.as_bytes(),
            )
        })
        .collect();
    let files: Vec<(&str, &[u8])> = files.iter().map(|(n, t)| (n.as_str(), *t)).collect();
    std::fs::write(&path, Package::write_files(manifest, &files).unwrap()).unwrap();
    let package = Package::read(&path).unwrap();
    let mods = [crate::mod_content::ContentMod {
        id: "bird".into(),
        content: Content::read(&path, &package.manifest).unwrap(),
        jars: vec![],
    }];
    let inventory = EnabledMods::new([("bird".into(), Side::Both)]);
    let root = crate::mod_content::resource_root(&base, dir.path(), &mods, dir.path(), &inventory)
        .unwrap();
    assert!(crate::mobs::world::with_resource_test_world(
        &root,
        &[],
        true,
        true,
        |_, _| {},
        |_, types| run(types)
    ));
}

#[test]
fn mod_types_over_the_creeper_enderman_and_drowned_templates_are_those_mobs() {
    with_types(
        &[
            ("swell", r#"{"template":"minecraft:creeper"}"#),
            (
                "tall",
                r#"{"template":"minecraft:creeper","dimensions":{"width":1.0,"height":2.2},"category":"creature"}"#,
            ),
            ("blink", r#"{"template":"minecraft:enderman"}"#),
            (
                "diver",
                r#"{"template":"minecraft:drowned","attributes":{"neoforge:swim_speed":3.0}}"#,
            ),
        ],
        |types| {
            let t = &types.types;
            let (vanilla, swell) = (&t["minecraft:creeper"], &t["bird:swell"]);
            assert_eq!(swell.species, Species::Creeper);
            assert_eq!(format!("{:?}", swell.brain), format!("{:?}", vanilla.brain));
            assert_eq!((swell.width, swell.height), (vanilla.width, vanilla.height));
            assert_eq!(swell.category, "monster");
            let tall = &t["bird:tall"];
            assert_eq!((tall.width, tall.height), (1.0, 2.2));
            assert_eq!(tall.category, "creature");
            let blink = &t["bird:blink"];
            assert_eq!(blink.species, Species::Enderman);
            assert_eq!(blink.height, t["minecraft:enderman"].height);
            let diver = &t["bird:diver"];
            assert_eq!(diver.species, Species::Drowned);
            assert_eq!(diver.attributes["neoforge:swim_speed"], 3.0);
            // such a mob builds its attribute map and the swim stroke reads the base.
            let mob = crate::mobs::Mob::new(
                1,
                std::sync::Arc::new(diver.clone()),
                horizon_core::geometry::Vec3::new(0.5, 1.0, 0.5),
                0.0,
            );
            assert_eq!(mob.kind.attributes.get(crate::mobs::SWIM_SPEED), Some(&3.0));
        },
    );
}
