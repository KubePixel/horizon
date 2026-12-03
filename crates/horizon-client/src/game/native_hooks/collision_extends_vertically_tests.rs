#![cfg(test)]
//! `collision_extends_vertically` heard by a block Part: the part's answer for the supporting
//! block replaces what the fence, wall and gate rule gave.
use crate::game::native_entity_refs::tests::with_game;
use horizon_core::position::BlockPos;
use mod_api::{BlockPart, CollisionExtendsVerticallyEvent, Hooks, LoopContext, Registrar};

/// Stone reaches above its cell, a fence does not.
struct Answer(bool);
#[mod_api::horizon_part]
impl BlockPart for Answer {
    fn collision_extends_vertically(
        &self,
        _: &dyn LoopContext,
        event: &mut CollisionExtendsVerticallyEvent,
    ) {
        event.extends = self.0;
    }
}
struct AnswerMod;
#[mod_api::__subscriptions]
impl Hooks for AnswerMod {
    fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let stone = r.block_key("minecraft:stone");
        r.block_part(stone, Answer(true));
        let fence = r.block_key("minecraft:oak_fence");
        r.block_part(fence, Answer(false));
    }
}

#[test]
#[ignore = "daily"]
fn a_block_part_decides_whether_a_block_reaches_above_its_cell() {
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("reach", Box::new(AnswerMod))].into();
    crate::game::api_values::install_parts(&mods).unwrap();
    mod_platform::testing::with_mods(mods, || {
        crate::entry::install_client_hooks();
        with_game(|game| {
            let registry = game.pack.assets.registry;
            let [stone, fence, dirt] = ["minecraft:stone", "minecraft:oak_fence", "minecraft:dirt"]
                .map(|name| registry.default_state(name).unwrap());
            let ask = |state, vanilla| {
                let mut extends = vanilla;
                crate::motion::native_collision_extends_vertically(
                    &game.loop_context,
                    BlockPos::new(1, 64, 1),
                    state,
                    &mut extends,
                );
                extends
            };
            assert!(ask(stone, false));
            assert!(!ask(fence, true));
            // No part: vanilla's answer stands.
            assert!(ask(dirt, true));
            assert!(!ask(dirt, false));
        })
    });
}
