//! Global loot modifiers as data (NeoForge's `global_loot_modifiers.json`), through the game:
//! a real block break, a mob kill and a chest's first access.
use super::*;
use crate::game::stand_break_loot_tests::game;

struct AddItem;
impl mod_api::LootModifierHandler for AddItem {
    fn apply(
        &self,
        mut generated: Vec<mod_api::ItemStack>,
        _: mod_api::LootModifierContext,
        fields: &str,
    ) -> std::result::Result<Vec<mod_api::ItemStack>, String> {
        let fields: serde_json::Value = serde_json::from_str(fields).map_err(|e| e.to_string())?;
        let item = fields["item"].as_str().ok_or("no item")?;
        let key = mod_api::__private::item_key(item).ok_or("unknown item")?;
        generated.push(mod_api::ItemStack::new(key, 1).ok_or("bad stack")?);
        Ok(generated)
    }
}
struct Adder;
#[mod_api::__subscriptions]
impl mod_api::Hooks for Adder {
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        r.loot_modifier_type("lm_test:add_item", std::sync::Arc::new(AddItem));
    }
}

/// A game whose world pack lists the modifiers below, run with the mod installed.
fn with_modified_game(name: &str, test: impl FnOnce(&mut Game<'_>)) {
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new(
        "lm_test",
        Box::new(Adder) as Box<dyn mod_api::Hooks>,
    )]
    .into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        let mut resources = None;
        let mut game = game(&mut resources);
        let dir = std::env::temp_dir().join(format!("horizon-glm-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let data = dir.join("datapacks/glm/data");
        let write = |path: &str, text: &str| {
            let path = data.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        let adds = |item: &str, conditions: &str| {
            format!(
                r#"{{"type":"lm_test:add_item","item":"minecraft:{item}","conditions":{conditions}}}"#
            )
        };
        let table =
            |id: &str| format!(r#"[{{"type":"neoforge:loot_table_id","loot_table_id":"{id}"}}]"#);
        let this_is = |kind: &str| {
            format!(
                r#"{{"type":"minecraft:entity_properties","entity":"this","predicate":{{"minecraft:entity_type":"minecraft:{kind}"}}}}"#
            )
        };
        write(
            "minecraft/loot_table/chests/glm_chest.json",
            r#"{"type":"minecraft:chest","pools":[{"rolls":1,"entries":[{"type":"minecraft:item","name":"minecraft:stick"}]}]}"#,
        );
        write(
            "neoforge/loot_modifiers/global_loot_modifiers.json",
            r#"{"entries":["glm:block","glm:place","glm:player","glm:wrong_table","glm:unknown","glm:broken","glm:mob","glm:killed","glm:chest"]}"#,
        );
        write(
            "glm/loot_modifiers/block.json",
            &adds("diamond", &table("minecraft:blocks/dirt")),
        );
        write(
            "glm/loot_modifiers/place.json",
            &adds(
                "iron_ingot",
                r#"[{"type":"minecraft:location_check","predicate":{"block":{"blocks":"minecraft:dirt"}}}]"#,
            ),
        );
        write(
            "glm/loot_modifiers/player.json",
            &adds("gold_ingot", &format!("[{}]", this_is("player"))),
        );
        write(
            "glm/loot_modifiers/wrong_table.json",
            &adds("coal", &table("minecraft:entities/skeleton")),
        );
        write(
            "glm/loot_modifiers/unknown.json",
            r#"{"type":"lm_test:nothing","conditions":[]}"#,
        );
        write("glm/loot_modifiers/broken.json", "{");
        write(
            "glm/loot_modifiers/mob.json",
            &adds(
                "emerald",
                &format!(
                    r#"[{{"type":"neoforge:loot_table_id","loot_table_id":"minecraft:entities/zombie"}},{}]"#,
                    this_is("zombie")
                ),
            ),
        );
        write(
            "glm/loot_modifiers/killed.json",
            &adds("lapis_lazuli", r#"[{"type":"minecraft:killed_by_player"}]"#),
        );
        write(
            "glm/loot_modifiers/chest.json",
            &adds("netherite_scrap", &table("minecraft:chests/glm_chest")),
        );
        std::fs::write(
            dir.join("datapacks/glm/pack.mcmeta"),
            r#"{"pack":{"description":"fixture"}}"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("datapacks.json"),
            r#"{"enabled":["file/glm"],"disabled":[]}"#,
        )
        .unwrap();
        game.world_root = dir;
        let root = game.options.resources.clone();
        let stack = crate::game::functions::pack_stack(
            &game.world_root,
            &root,
            &horizon_assets::resource_source::ResourceSource::directory(root.clone()),
            &Default::default(),
            false,
            &[],
            &[],
        );
        game.world_tables = game.stage_world_tables(&stack, false, &root).unwrap().0;
        assert!(game.has_loot_modifiers());
        let loot = horizon_client::structure_blocks::load_thread_loot_data(
            &game.options.resources,
            &game.pack_files(),
            game.res.item_defaults(),
        );
        game.server_loot.set(loot);
        test(&mut game);
    });
}

fn has_item(game: &mut Game<'_>, item: &str) -> bool {
    game.run_command(&format!(
        "execute if entity @e[type=item,nbt={{Item:{{id:\"minecraft:{item}\"}}}}]"
    ))
}

#[test]
#[ignore = "daily"]
fn a_broken_block_runs_the_modifiers_whose_conditions_hold() {
    with_modified_game("block", |game| {
        assert!(game.run_command("gamemode survival"));
        assert!(game.run_command("setblock 5 100 5 minecraft:dirt"));
        assert!(game.player_break_block([5, 100, 5]).unwrap());
        assert!(has_item(game, "dirt"), "the table's own drop stays");
        assert!(has_item(game, "diamond"), "the table id matches");
        assert!(
            has_item(game, "iron_ingot"),
            "location_check sees the broken block"
        );
        assert!(
            has_item(game, "gold_ingot"),
            "entity_properties sees the player"
        );
        assert!(!has_item(game, "coal"), "another table's modifier");
        assert!(!has_item(game, "emerald") && !has_item(game, "lapis_lazuli"));
    });
}

#[test]
#[ignore = "daily"]
fn a_mob_kill_runs_the_modifiers_without_a_loot_drops_listener() {
    with_modified_game("mob", |game| {
        assert!(game.run_command("difficulty normal"));
        assert!(game.run_command("summon zombie 2.5 100 8.5 {NoAI:1b,PersistenceRequired:1b}"));
        assert!(game.run_command("kill @e[type=zombie]"));
        game.tick_server(false).unwrap();
        assert!(has_item(game, "emerald"), "the zombie is `this`");
        assert!(!has_item(game, "lapis_lazuli"), "no player killed it");
        assert!(!has_item(game, "diamond"), "block table's modifier");
    });
}

#[test]
#[ignore = "daily"]
fn a_chests_first_roll_runs_the_modifiers() {
    with_modified_game("chest", |game| {
        assert!(game.run_command(
            "setblock 8 100 8 minecraft:chest{LootTable:\"minecraft:chests/glm_chest\"}"
        ));
        assert!(game.run_command(
            "execute if items block 8 100 8 container.* minecraft:stick run say rolled"
        ));
        assert!(
            game.run_command(
                "execute if items block 8 100 8 container.* minecraft:netherite_scrap"
            )
        );
        assert!(!game.run_command("execute if items block 8 100 8 container.* minecraft:diamond"));
    });
}
