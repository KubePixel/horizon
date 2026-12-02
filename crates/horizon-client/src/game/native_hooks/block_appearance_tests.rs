#![cfg(test)]
//! A glass part answering `block_appearance` makes the glass look like the block asking, on its
//! top, to a mod asking `level_block_appearance`; other blocks look like themselves.
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::chunk::Chunk;
use horizon_core::geometry::Direction;
use mod_api::{BlockAppearanceEvent, BlockPart, Hooks, Host, ModEntry, Registrar};
use std::sync::Arc;

struct Facade;
#[mod_api::horizon_part]
impl BlockPart for Facade {
    fn block_appearance(&self, _: &dyn Host, event: &mut BlockAppearanceEvent<'_>) {
        if event.side == mod_api::Direction::Up
            && let Some(asking) = event.query_state
        {
            *event.appearance = asking;
        }
    }
}
struct Register;
#[mod_api::__subscriptions]
impl Hooks for Register {
    fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let block = r.block_key("minecraft:glass");
        r.block_part(block, Facade);
    }
}

#[test]
#[ignore = "daily"]
fn a_part_answers_the_state_its_block_looks_like() {
    let mods = vec![ModEntry::new("facade", Box::new(Register))];
    mod_platform::testing::with_mods(mods.into(), || {
        with_game(|game| {
            game.world
                .chunks
                .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
            let registry = game.pack.assets.registry;
            let glass = registry.default_state("minecraft:glass").unwrap();
            let dirt = registry.default_state("minecraft:dirt").unwrap();
            game.world.set(1, 64, 1, glass).unwrap();
            game.world.set(2, 64, 1, dirt).unwrap();
            let epoch = game.native_lifecycle.epoch().unwrap();
            let level = mod_api::LevelRef::new(epoch, game.dim.key());
            let ask = |game: &crate::game::Game<'_>, pos, side| {
                game.level_block_appearance(level, pos, side, Some(dirt), Some([2, 64, 1]))
            };
            assert_eq!(ask(game, [1, 64, 1], Direction::Up), Some(dirt));
            assert_eq!(ask(game, [1, 64, 1], Direction::North), Some(glass));
            assert_eq!(ask(game, [2, 64, 1], Direction::Up), Some(dirt));
            assert_eq!(
                game.level_block_appearance(level, [1, 64, 1], Direction::Up, None, None),
                Some(glass),
                "no asking block"
            );
        });
    });
}
