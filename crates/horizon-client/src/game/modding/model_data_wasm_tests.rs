#![cfg(test)]
//! A compiled guest's model data (docs/design/mod-api/model-data.md, slice 9): its property, data
//! model and face-hiding rule register, its block entity's `block_model_data` and `block_aux_light`
//! answers reach the store, and `request_model_data_update` and `level_model_data` cross to the
//! game's client host.
use crate::game::native_entity_refs::tests::with_game_role;
use horizon_client::containers::{BlockEntity, ModBlockEntity, ModBlockEntityFields};
use horizon_client::model_data;
use mod_api::ModelValue;

const OBSERVER: &str = "wasm_model_data_observer";
const PIPE: &str = "wasm_fixture:pipe";
const STONE: &str = "minecraft:block/stone";
const DIRT: &str = "minecraft:block/dirt";

#[test]
#[ignore = "needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD"]
fn a_compiled_guests_model_data_reaches_the_store_the_models_and_the_light() {
    crate::game::in_own_process(
        "game::model_data_wasm_tests::a_compiled_guests_model_data_reaches_the_store_the_models_and_the_light",
        || {
            horizon_guest_stack::run_on_guest_stack(|| {
                use crate::game::execution_role::ExecutionRole;
                use horizon_client::chunk::Chunk;
                struct Observer;
                #[mod_api::__subscriptions]
                impl mod_api::Hooks for Observer {}
                let mut mods =
                    crate::game::block_entity_tick_reply_tests::wasm_mods_with(&[OBSERVER]);
                mods.push(mod_api::ModEntry::new(OBSERVER, Box::new(Observer)));
                let mods: mod_api::Mods = mods.into();
                let _standalone =
                    horizon_client::models::standalone_fixture(vec![STONE.into(), DIRT.into()]);
                mod_platform::testing::with_mods(mods.clone(), || {
                    crate::game::api_values::install_parts(&mods).unwrap();
                    mod_api::__private::mark_game_thread();
                    // The prepared root is built with the guest's pipe block.
                    let base = std::path::PathBuf::from(
                        std::env::var_os("HORIZON_TEST_RESOURCES").unwrap(),
                    );
                    let root = crate::game::mods::content_root(&base, &Default::default())
                        .unwrap()
                        .prepared()
                        .to_path_buf();
                    crate::game::mods::register_model_properties(ExecutionRole::Client);
                    let registry = model_data::properties().expect("the guest's property");
                    assert!(registry.id_of("wasm_fixture:sides").is_some());
                    let rules = horizon_client::mesher::face_hiding::installed_rules();
                    assert_eq!(rules.len(), 1);
                    assert_eq!(rules[0].block, PIPE);
                    assert_eq!(rules[0].hides, [PIPE]);
                    assert_eq!(rules[0].sides, 0b11_0000);

                    with_game_role(root, ExecutionRole::Client, |game| {
                        game.options.execution_role = ExecutionRole::Client;
                        game.streaming
                            .insert_remote(&mut game.world, Chunk::empty(0, 0));
                        let pipe = game.pack.assets.registry.default_state(PIPE).unwrap();
                        let min_y = game.world.layout().min_y();
                        let at = [5, 70, 5];
                        let put = |game: &mut crate::game::Game<'_>, data: Vec<i32>| {
                            game.world.set(at[0], at[1], at[2], pipe).unwrap();
                            let entity = ModBlockEntity::new(
                                PIPE.into(),
                                ModBlockEntityFields {
                                    data,
                                    ..Default::default()
                                },
                            );
                            game.world
                                .block_entities
                                .insert((at[0], at[1], at[2]), BlockEntity::Mod(Box::new(entity)));
                        };
                        // The guest's break sound hook asks for an answer through the host. Streaming
                        // may still replace the chunk under load, so the block and entity are put
                        // again until the answer is stored, within a deadline.
                        let ask = |game: &mut crate::game::Game<'_>,
                                   data: Vec<i32>,
                                   stored: &dyn Fn(&crate::game::Game<'_>) -> bool| {
                            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
                            loop {
                                put(game, data.clone());
                                game.audio.capture = Some(Vec::new());
                                game.play_break_sound(at, pipe);
                                game.flush_model_data_requests();
                                if stored(game) {
                                    return;
                                }
                                assert!(
                                    std::time::Instant::now() < deadline,
                                    "no stored answer: block {:?}, entity {}",
                                    game.world.block(at[0], at[1], at[2]),
                                    game.world.block_entities.contains_key(&(at[0], at[1], at[2]))
                                );
                                std::thread::sleep(std::time::Duration::from_millis(50));
                            }
                        };
                        let slots = |game: &crate::game::Game<'_>| {
                            let data = game
                                .world
                                .model_data
                                .get(at[0], at[1], at[2], min_y)
                                .unwrap();
                            game.pack
                                .render
                                .model_catalog
                                .data_slots(pipe, data)
                                .unwrap()
                        };
                        let slot_of = |game: &crate::game::Game<'_>, name: &str| {
                            game.pack
                                .render
                                .model_catalog
                                .standalone_slot(name)
                                .unwrap()
                        };
                        assert!(
                            game.pack.render.model_catalog.has_data_selectors(),
                            "the guest's data model was bound at load"
                        );
                        // The guest's tint list (`block_dynamic_tint_values`): found among the states
                        // that listen, asked at the tick's end for the written block, stored per
                        // position for the job that meshes its section.
                        game.refresh_render_visibility();
                        assert!(
                            game.world.positional.get(pipe.0 as usize) == Some(&true),
                            "the guest's pipe answers a positional hook"
                        );

                        // Sides 0b101, aux light 7: bit 0 picks the stone part only.
                        ask(game, vec![0b101, 7], &|game| {
                            game.world
                                .model_data
                                .get(at[0], at[1], at[2], min_y)
                                .is_some()
                        });
                        assert_eq!(
                            game.level_model_data(at)
                                .iter()
                                .map(|e| (e.property.as_str(), e.value.clone()))
                                .collect::<Vec<_>>(),
                            [("wasm_fixture:sides", ModelValue::Bits(0b101))]
                        );
                        assert_eq!(slots(game), [slot_of(game, STONE)]);
                        assert_eq!(
                            game.world.model_data.aux(at[0], at[1], at[2], min_y),
                            Some(7)
                        );

                        // A new answer selects the parts of its data and clears the light.
                        ask(game, vec![0b111, 0], &|game| {
                            game.world
                                .model_data
                                .aux(at[0], at[1], at[2], min_y)
                                .is_none()
                                && game.level_model_data(at).len() == 1
                                && matches!(
                                    game.level_model_data(at)[0].value,
                                    ModelValue::Bits(0b111)
                                )
                        });
                        assert_eq!(slots(game), [slot_of(game, STONE), slot_of(game, DIRT)]);
                        assert_eq!(game.world.model_data.aux(at[0], at[1], at[2], min_y), None);
                        let section = (0, (at[1] - min_y) >> 4, 0);
                        assert_eq!(
                            game.world
                                .model_data
                                .capture(section, min_y)
                                .tint_values(at[0], at[1], at[2]),
                            Some(&[0x12_3400 | (at[1] as u32 & 0xFF)][..]),
                            "the guest's tint list reaches the job's snapshot"
                        );
                    });
                });
            })
        },
    );
}
