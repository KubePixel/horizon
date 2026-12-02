#![cfg(test)]
//! Registries mods declare in code read like the game's (`host.registry_entry`,
//! `registry_entries`, `registry_entry_in_tag`), their tags from
//! `data/<ns>/tags/<registry namespace>/<registry path>/`.
use mod_api::{Hooks, ModEntry, Registrar, RegistrationContext};

struct Chemlib;

#[mod_api::__subscriptions]
impl Hooks for Chemlib {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.declare_mod_registry("chemical").unwrap();
        r.register_mod_registry_entry("chemlib:chemical", "chemlib:water")
            .unwrap();
        r.register_mod_registry_entry("chemlib:chemical", "chemlib:steam")
            .unwrap();
    }
}

#[test]
#[ignore = "daily"]
fn a_mod_registry_reads_like_the_games() {
    crate::game::in_own_process(
        "game::mod_registry_entries_tests::a_mod_registry_reads_like_the_games",
        isolated,
    );
}

fn isolated() {
    use crate::game::native_entity_refs::tests::with_game;
    let mods: mod_api::Mods = vec![ModEntry::new("chemlib", Box::new(Chemlib))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            let water = game
                .registry_entry("chemlib:chemical", "chemlib:water")
                .expect("an entry");
            assert_eq!(water.id.to_string(), "chemlib:water");
            assert_eq!(
                game.registry_entry("chemlib:chemical", "chemlib:lava"),
                None
            );
            let entries: Vec<String> = game
                .registry_entries("chemlib:chemical")
                .unwrap()
                .iter()
                .map(ToString::to_string)
                .collect();
            assert_eq!(entries, ["chemlib:water", "chemlib:steam"]);
            // Without the world's tables a tag has no members: an answer, not a refusal.
            assert_eq!(
                game.registry_entry_in_tag(&water, "chemlib:liquids"),
                Some(false)
            );
        });
    });
}

/// The compiled guest's registry reads like the native one's: declared and filled across the
/// wasm boundary (the fixture registers it beside its observer).
#[test]
#[ignore = "needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD"]
fn a_compiled_guests_mod_registry_reads_like_the_games() {
    crate::game::in_own_process(
        "game::mod_registry_entries_tests::a_compiled_guests_mod_registry_reads_like_the_games",
        || {
            horizon_guest_stack::run_on_guest_stack(|| {
                const OBSERVER: &str = "wasm_mod_registry_observer";
                struct Observer;
                #[mod_api::__subscriptions]
                impl Hooks for Observer {}
                let mut mods = super::block_entity_tick_reply_tests::wasm_mods_with(&[OBSERVER]);
                mods.push(ModEntry::new(OBSERVER, Box::new(Observer)));
                let mods: mod_api::Mods = mods.into();
                mod_platform::testing::with_mods(mods.clone(), || {
                    crate::game::api_values::install_parts(&mods).unwrap();
                    crate::game::native_entity_refs::tests::with_game(|game| {
                        let entries: Vec<String> = game
                            .registry_entries("wasm_fixture:chemical")
                            .unwrap()
                            .iter()
                            .map(ToString::to_string)
                            .collect();
                        assert_eq!(entries, ["wasm_fixture:water", "wasm_fixture:steam"]);
                        assert!(
                            game.registry_entry("wasm_fixture:chemical", "wasm_fixture:steam")
                                .is_some()
                        );
                    });
                });
            })
        },
    );
}

/// A mod registry's tags load from `data/<ns>/tags/<registry namespace>/<registry path>/` with
/// the game's tag loader (references to other tags included), as the world loads them.
#[test]
fn mod_registry_tags_load_from_the_registrys_own_folder() {
    let root = tempfile::tempdir().unwrap();
    // A root built with the mod installed lists its namespace.
    std::fs::write(
        root.path().join("horizon-mod-content.json"),
        r#"["chemlib"]"#,
    )
    .unwrap();
    let folder = root.path().join("data/chemlib/tags/chemlib/chemical");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("gases.json"), r#"{"values":["chemlib:steam"]}"#).unwrap();
    std::fs::write(
        folder.join("all.json"),
        r##"{"values":["chemlib:water","#chemlib:gases"]}"##,
    )
    .unwrap();
    let tags = horizon_client::items::load_tags(
        root.path(),
        "chemlib/chemical",
        &horizon_world::loot::PackOverlay::default(),
    )
    .unwrap();
    let all = &tags["chemlib:all"];
    assert!(
        all.contains("chemlib:water") && all.contains("chemlib:steam"),
        "{all:?}"
    );
}
