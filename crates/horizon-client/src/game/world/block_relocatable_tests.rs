#![cfg(test)]
//! `BlockPart::block_relocatable` (NeoForge's `IBlockExtension.getRelocability`): a block whose
//! part keeps it in place refuses a moving structure's assembly, with nothing moved.
use super::Game;
use mod_api::{BlockPart, BlockRelocatableEvent, LevelHost, Registrar, RegistrationContext};

/// Keeps every block it is attached to in place.
struct Anchored;

#[mod_api::horizon_part]
impl BlockPart for Anchored {
    fn block_relocatable(&self, _: &dyn LevelHost, event: &mut BlockRelocatableEvent) {
        event.relocatable = false;
    }
}

struct Mod;

#[mod_api::__subscriptions]
impl mod_api::Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let obsidian = r.block_key("minecraft:obsidian");
        r.block_part(obsidian, Anchored);
    }
}

#[test]
#[ignore = "daily"]
fn an_anchored_block_refuses_assembly() {
    crate::game::in_own_process(
        "game::block_relocatable_tests::an_anchored_block_refuses_assembly",
        isolated,
    );
}

fn isolated() {
    use crate::game::native_entity_refs::tests::with_game;
    let root = std::env::temp_dir().join(format!("horizon-relocatable-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("data")).unwrap();
    crate::save::write_dat(
        &root.join("level.dat"),
        horizon_core::nbt::Tag::compound([(
            "Data",
            horizon_core::nbt::Tag::Compound(Default::default()),
        )]),
    )
    .unwrap();
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("anchor", Box::new(Mod))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game: &mut Game<'_>| {
            game.world_root = root.clone();
            game.world.carrier_data_existed_at_open = true;
            game.world.chunks.insert(
                (0, 0),
                std::sync::Arc::new(horizon_client::chunk::Chunk::empty(0, 0)),
            );
            let registry = game.pack.assets.registry;
            let obsidian = registry.default_state("minecraft:obsidian").unwrap();
            let stone = registry.default_state("minecraft:stone").unwrap();
            game.world.set(2, 64, 2, stone).unwrap();
            game.world.set(3, 64, 2, obsidian).unwrap();
            let level = game.level(game.dim.id()).unwrap();
            assert_eq!(
                game.level_assemble_structure(level, &[[2, 64, 2], [3, 64, 2]]),
                Err(mod_api::StructureRefusal::Unsupported { pos: [3, 64, 2] })
            );
            assert_eq!(game.world.block(2, 64, 2), stone, "nothing moved");
            assert!(
                game.level_assemble_structure(level, &[[2, 64, 2]]).is_ok(),
                "stone lifts"
            );
        });
    });
    let _ = std::fs::remove_dir_all(&root);
}
