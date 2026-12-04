#![cfg(test)]
//! `IItemExtension.setDamage` reached through the engine's real routes: the `/item modify`
//! `set_damage` function, a loot table's `set_damage` function rolled by `/loot`, and the repair
//! recipe's result out of a real crafting grid. A mod part caps the stored damage at 3.
use crate::game::commands::items::Slot;
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::items::ItemStack;
use horizon_world::loot::{LootData, PackOverlay};
use mod_api::{Hooks, ItemPart, ModEntry, Registrar};
use std::sync::Arc;

struct Capped;
#[mod_api::horizon_part]
impl ItemPart for Capped {
    fn set_damage(&self, _: &dyn mod_api::Host, event: &mut mod_api::SetDamageEvent<'_>) {
        event.damage = event.damage.min(3);
    }
}
struct Parts;
#[mod_api::__subscriptions]
impl Hooks for Parts {
    fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let key = r.item_key("minecraft:iron_sword");
        r.item_part(key, Capped);
    }
}

fn slot_damage(game: &mut crate::game::Game<'_>, slot: usize) -> Option<(String, u32)> {
    game.slot_get(&Slot::Block([4, 200, 4], slot))
        .map(|s| (s.item.to_string(), s.damage))
}

#[test]
#[ignore = "daily"]
fn set_damage_part_caps_item_modify_loot_and_repair_results() {
    crate::game::in_own_process(
        "game::set_damage_command_tests::set_damage_part_caps_item_modify_loot_and_repair_results",
        isolated,
    );
}

fn isolated() {
    // The executable installs these at start-up; a test process does it itself.
    crate::native_client_hooks::install_set_damage(
        crate::game::native_item_menu_parts::crafting_set_damage,
    );
    horizon_world::native_load_hooks::install_loot_set_damage(
        crate::game::api_values::dispatch_loot_set_damage,
    );
    let mods: mod_api::Mods = vec![ModEntry::new("capped", Box::new(Parts))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            game.build_registries();
            game.set_allow_commands(true);
            game.world
                .chunks
                .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
            game.block_ticks
                .add_empty_chunk(horizon_core::position::ChunkPos::new(0, 0))
                .unwrap();
            let table = serde_json::json!({"pools":[{"rolls":1,"entries":[
                {"type":"minecraft:item","name":"minecraft:iron_sword",
                 "modifier":{"type":"minecraft:set_damage","damage":0.5}},
            ]}]});
            let files = [(
                "loot_table/test:worn".into(),
                vec![serde_json::to_vec(&table).unwrap()],
            )];
            let loot = LootData::load(
                &game.options.resources,
                &PackOverlay {
                    files: &files,
                    ..PackOverlay::NONE
                },
                game.res.item_defaults(),
            )
            .unwrap();
            game.server_loot.set(Some(Arc::new(loot)));

            // `/item modify … set_damage`: 0.6 durability left of a 250-use tool is 100 wear;
            // the sword's part caps it at 3, the axe has no part.
            assert!(game.run_command("setblock 4 200 4 furnace destroy"));
            for (item, expected) in [("iron_sword", 3), ("iron_axe", 99)] {
                assert!(game.run_command(&format!(
                    "item replace block 4 200 4 container.1 with minecraft:{item}"
                )));
                assert!(game.run_command(
                    r#"item modify block 4 200 4 container.1 {"type":"minecraft:set_damage","damage":0.6}"#
                ));
                assert_eq!(
                    slot_damage(&mut *game, 1),
                    Some((format!("minecraft:{item}"), expected)),
                    "{item}"
                );
            }

            // A real table roll: the table's own `set_damage` function runs in the engine.
            let mut random = horizon_core::random::LegacyRandom::new(1);
            let rolled = game
                .server_loot
                .get()
                .expect("the table is loaded")
                .roll("test:worn", &mut random, 0.0, None, None);
            assert_eq!(
                rolled.iter().map(|s| (s.item.to_string(), s.damage)).collect::<Vec<_>>(),
                vec![("minecraft:iron_sword".to_string(), 3)],
                "loot"
            );

            // The repair recipe over a crafting grid: two swords with 150 wear leave
            // 100 + 100 + 12 of 250, so 38 wear; a part caps it, no part keeps it.
            let worn = |item: &str| {
                let mut s = ItemStack::new(item, 1);
                s.damage = 150;
                Some(s)
            };
            let craft = |game: &crate::game::Game<'_>, item: &str| {
                let mut grid = vec![None; 9];
                grid[0] = worn(item);
                grid[1] = worn(item);
                game.recipes()
                    .find_for(
                        &game.loop_context,
                        horizon_client::crafting::Crafter::NOBODY,
                        &grid,
                        3,
                        &|_| None,
                    )
                    .map(|(_, r)| r.damage)
            };
            assert_eq!(craft(game, "minecraft:iron_sword"), Some(3), "sword repair");
            assert_eq!(craft(game, "minecraft:iron_axe"), Some(38), "axe repair");
        });
    });
}
