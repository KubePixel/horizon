#![cfg(test)]
//! `bubble_column_direction` heard by a block Part: the part's answer for the block below the
//! water replaces what the tags gave, only on an authoritative server.
use crate::game::native_entity_refs::tests::with_game;
use horizon_core::position::BlockPos;
use horizon_world::level::{BubbleColumnDirection as Direction, LevelAccess};
use mod_api::{
    BlockPart, BubbleColumnDirection, BubbleColumnDirectionEvent, Hooks, LevelHost, Registrar,
};
use std::sync::Arc;

/// Stone is made to drag down, soul sand to start nothing.
struct Answer(BubbleColumnDirection);
#[mod_api::horizon_part]
impl BlockPart for Answer {
    fn bubble_column_direction(
        &self,
        _: &dyn LevelHost,
        event: &mut BubbleColumnDirectionEvent<'_>,
    ) {
        *event.direction = self.0;
    }
}
struct AnswerMod;
#[mod_api::__subscriptions]
impl Hooks for AnswerMod {
    fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let stone = r.block_key("minecraft:stone");
        r.block_part(stone, Answer(BubbleColumnDirection::Down));
        let sand = r.block_key("minecraft:soul_sand");
        r.block_part(sand, Answer(BubbleColumnDirection::None));
    }
}

#[test]
#[ignore = "daily"]
fn a_block_part_decides_the_direction_of_the_bubble_column_over_it() {
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("bubbles", Box::new(AnswerMod))].into();
    crate::game::api_values::install_parts(&mods).unwrap();
    mod_platform::testing::with_mods(mods, || {
        with_game(|game| {
            game.options.dedicated = Some(Vec::new());
            let registry = game.pack.assets.registry;
            let [stone, sand, dirt] = ["minecraft:stone", "minecraft:soul_sand", "minecraft:dirt"]
                .map(|name| registry.default_state(name).unwrap());
            game.with_level(|_, level, _| {
                // The part answers whatever the tags did; a block with no part keeps the tags'.
                let at = BlockPos::new(0, 64, 0);
                let ask = |state, vanilla| level.adjust_bubble_column_direction(at, state, vanilla);
                assert_eq!(ask(stone, Direction::None), Direction::Down);
                assert_eq!(ask(sand, Direction::Up), Direction::None);
                assert_eq!(ask(dirt, Direction::Up), Direction::Up);
                // A client's prediction does not ask.
                level.native_authoritative = false;
                assert_eq!(
                    level.adjust_bubble_column_direction(
                        BlockPos::new(0, 64, 0),
                        stone,
                        Direction::None
                    ),
                    Direction::None
                );
            });
        })
    });
}

/// Stone drags a column down only at the position it was given, read from the event's `pos`.
struct At(BlockPos);
#[mod_api::horizon_part]
impl BlockPart for At {
    fn bubble_column_direction(
        &self,
        _: &dyn LevelHost,
        event: &mut BubbleColumnDirectionEvent<'_>,
    ) {
        if event.pos == self.0 {
            *event.direction = BubbleColumnDirection::Down;
        }
    }
}
struct AtMod;
#[mod_api::__subscriptions]
impl Hooks for AtMod {
    fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let stone = r.block_key("minecraft:stone");
        r.block_part(stone, At(BlockPos::new(5, 64, 7)));
    }
}

/// Two waters over stone run their scheduled tick (`LiquidBlock.tick` filling the column): the
/// part is told the stone's position, so only the water over (5, 64, 7) becomes a column.
#[test]
#[ignore = "daily"]
fn a_block_part_is_told_where_the_block_below_the_column_is() {
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("at", Box::new(AtMod))].into();
    crate::game::api_values::install_parts(&mods).unwrap();
    mod_platform::testing::with_mods(mods, || {
        with_game(|game| {
            game.options.dedicated = Some(Vec::new());
            game.world
                .chunks
                .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
            let registry = game.pack.assets.registry;
            let [stone, water] = ["minecraft:stone", "minecraft:water"]
                .map(|name| registry.default_state(name).unwrap());
            for x in [5, 6] {
                game.world.set(x, 64, 7, stone).unwrap();
                game.world.set(x, 65, 7, water).unwrap();
            }
            game.with_level(|behaviours, level, ticks| {
                level.native_authoritative = true;
                for x in [5, 6] {
                    behaviours.scheduled_block_tick(level, ticks, BlockPos::new(x, 65, 7));
                }
            });
            let column = registry
                .resolve(&horizon_world::chunk::BlockState {
                    name: "minecraft:bubble_column".into(),
                    properties: [("drag".into(), "true".into())].into(),
                })
                .unwrap();
            assert_eq!(game.world.block(5, 65, 7), column);
            assert_eq!(game.world.block(6, 65, 7), water);
        })
    });
}
