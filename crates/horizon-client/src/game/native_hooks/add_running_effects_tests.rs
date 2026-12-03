#![cfg(test)]
//! `BlockPart::add_running_effects` (NeoForge's `IBlockExtension.addRunningEffects`).
use crate::game::{native_entity_refs::tests::with_game, *};
use horizon_client::chunk::Chunk;
use horizon_core::geometry::Vec3;
use mod_api::{
    AddRunningEffectsEvent, BlockPart, BlockPos, ClientHost, Flow, Hooks, ModEntry, Registrar,
};
use std::sync::{Arc, Mutex};

type Asked = Arc<Mutex<Vec<(BlockPos, bool)>>>;
struct OwnDust(Asked);
#[mod_api::horizon_part]
impl BlockPart for OwnDust {
    fn add_running_effects(
        &self,
        _: &mut dyn ClientHost,
        event: &mut AddRunningEffectsEvent,
    ) -> Flow {
        self.0
            .lock()
            .unwrap()
            .push((event.pos, event.entity.is_some()));
        Flow::Cancel
    }
}
struct Register(Asked);
#[mod_api::__subscriptions]
impl Hooks for Register {
    fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let block = r.block_key("minecraft:sand");
        r.block_part(block, OwnDust(self.0.clone()));
    }
}

/// A runner on sand asks sand's part about the block under its feet, with the runner; one on
/// stone does not.
#[test]
#[ignore = "daily"]
fn a_block_part_is_asked_for_sprint_dust() {
    let asked = Asked::default();
    let mods: mod_api::Mods = vec![ModEntry::new("dust", Box::new(Register(asked.clone())))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            game.world
                .chunks
                .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
            let registry = game.pack.assets.registry;
            let sand = registry.default_state("minecraft:sand").unwrap();
            let stone = registry.default_state("minecraft:stone").unwrap();
            game.world.set(2, 63, 2, sand).unwrap();
            game.world.set(5, 63, 2, stone).unwrap();
            let run = |game: &mut Game<'_>, x: f64| {
                let feet = Vec3::new(x, 64.0, 2.5);
                game.sprint_particle(feet, Vec3::new(0.3, 0.0, 0.0), None, 0.6, None, |_| {
                    Some((0.5, 0.5))
                });
            };
            run(game, 2.5);
            run(game, 5.5);
            assert_eq!(
                *asked.lock().unwrap(),
                vec![(BlockPos::new(2, 63, 2), true)]
            );
        });
    });
}
