#![cfg(test)]
//! `on_destroyed_by_player` gets the cell's fluid (`IBlockExtension.onDestroyedByPlayer`'s `fluid`).
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::{chunk::Chunk, motion::PlayerMotion};
use horizon_core::{geometry::Vec3, position::ChunkPos};
use mod_api::{
    BlockPart, Hooks, ModEntry, OnDestroyedByPlayerEvent, Registrar, RegistrationContext,
    ServerHost,
};
use std::sync::{Arc, Mutex};

type Seen = Arc<Mutex<Vec<bool>>>;
struct Watch(Seen);
#[mod_api::horizon_part]
impl BlockPart for Watch {
    fn on_destroyed_by_player(
        &self,
        _: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        self.0.lock().unwrap().push(!event.fluid.is_empty());
        None
    }
}
struct Register(Seen);
#[mod_api::__subscriptions]
impl Hooks for Register {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let block = r.block_key("minecraft:oak_slab");
        r.block_part(block, Watch(self.0.clone()));
    }
}

/// A waterlogged slab's break tells its part the cell holds water; a dry one's does not.
#[test]
#[ignore = "daily"]
fn a_destroy_part_is_told_the_cells_fluid() {
    let seen = Seen::default();
    let mods: mod_api::Mods = vec![ModEntry::new("fluid", Box::new(Register(seen.clone())))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            game.options.dedicated = Some(Vec::new());
            let scratch = std::env::temp_dir().join(format!(
                "horizon-destroyed-fluid-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            std::fs::create_dir_all(&scratch).unwrap();
            game.world_root = scratch.clone();
            game.player = Some(PlayerMotion::new(game.motion, Vec3::new(4.5, 62.0, 4.5)).unwrap());
            game.player.as_mut().unwrap().ground.on_ground = true;
            game.creative = false;
            game.build_registries();
            game.set_allow_commands(true);
            assert!(game.run_command("gamemode survival"));
            game.world
                .chunks
                .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
            game.block_ticks
                .add_empty_chunk(ChunkPos::new(0, 0))
                .unwrap();
            let registry = game.pack.assets.registry;
            for waterlogged in ["false", "true"] {
                let slab = registry
                    .resolve(&horizon_world::chunk::BlockState {
                        name: "minecraft:oak_slab".into(),
                        properties: [
                            ("type".to_string(), "bottom".to_string()),
                            ("waterlogged".to_string(), waterlogged.to_string()),
                        ]
                        .into(),
                    })
                    .unwrap();
                game.world.set(5, 63, 4, slab).unwrap();
                game.break_block([5, 63, 4]).unwrap();
            }
            assert_eq!(*seen.lock().unwrap(), vec![false, true]);
            std::fs::remove_dir_all(scratch).unwrap();
        });
    });
}
