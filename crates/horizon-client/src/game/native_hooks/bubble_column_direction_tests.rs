#![cfg(test)]
//! `bubble_column_direction` heard by a block Part: the part's answer for the block below the
//! water replaces what the tags gave, only on an authoritative server.
use crate::game::native_entity_refs::tests::with_game;
use horizon_world::level::{BubbleColumnDirection as Direction, LevelAccess};
use mod_api::{
    BlockPart, BubbleColumnDirection, BubbleColumnDirectionEvent, Hooks, LevelHost, Registrar,
};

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
                let ask = |state, vanilla| level.adjust_bubble_column_direction(state, vanilla);
                assert_eq!(ask(stone, Direction::None), Direction::Down);
                assert_eq!(ask(sand, Direction::Up), Direction::None);
                assert_eq!(ask(dirt, Direction::Up), Direction::Up);
                // A client's prediction does not ask.
                level.native_authoritative = false;
                assert_eq!(
                    level.adjust_bubble_column_direction(stone, Direction::None),
                    Direction::None
                );
            });
        })
    });
}
