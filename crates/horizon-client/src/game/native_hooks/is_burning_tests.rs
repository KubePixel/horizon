#![cfg(test)]
//! `BlockPart::is_burning` (NeoForge's `IBlockExtension.isBurning`).
use crate::game::{native_entity_refs::tests::with_game, *};
use horizon_client::chunk::Chunk;
use horizon_core::geometry::Vec3;
use mod_api::{BlockPart, Hooks, IsBurningEvent, ModEntry, Registrar, RegistrationContext};
use std::sync::Arc;

/// Sets every answer to `burns`.
struct Burns(bool);
#[mod_api::horizon_part]
impl BlockPart for Burns {
    fn is_burning(&self, _: &dyn mod_api::LoopContext, event: &mut IsBurningEvent) {
        event.burning = self.0;
    }
}
struct Register;
#[mod_api::__subscriptions]
impl Hooks for Register {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let stone = r.block_key("minecraft:stone");
        r.block_part(stone, Burns(true));
        let fire = r.block_key("minecraft:fire");
        r.block_part(fire, Burns(false));
    }
}

/// The fire-contact test of a box: stone burns as fire does, fire does not, with the parts;
/// vanilla's answers without them.
#[test]
#[ignore = "daily"]
fn block_parts_decide_what_sets_a_toucher_on_fire() {
    crate::game::in_own_process(
        "game::native_hooks::is_burning_tests::block_parts_decide_what_sets_a_toucher_on_fire",
        || {
            let contact = |game: &mut Game<'_>, block: &str| {
                game.world
                    .chunks
                    .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
                let registry = game.pack.assets.registry;
                let state = registry.default_state(block).unwrap();
                game.world.set(2, 63, 2, state).unwrap();
                let bounds = horizon_core::geometry::Aabb::new(
                    Vec3::new(2.2, 63.2, 2.2),
                    Vec3::new(2.8, 63.8, 2.8),
                );
                let context = &game.loop_context;
                crate::motion::fire_contact_with(
                    &game.world,
                    registry,
                    bounds,
                    &mut |pos, state, burning| {
                        crate::game::is_burning(context, 0, pos, state, burning)
                    },
                )
            };
            with_game(|game| {
                assert_eq!(contact(game, "minecraft:stone"), 0.0);
                assert_eq!(contact(game, "minecraft:fire"), 1.0);
            });
            let mods: mod_api::Mods = vec![ModEntry::new("burn", Box::new(Register))].into();
            mod_platform::testing::with_mods(mods.clone(), || {
                crate::game::api_values::install_parts(&mods).unwrap();
                with_game(|game| {
                    assert_eq!(contact(game, "minecraft:stone"), 1.0);
                    assert_eq!(contact(game, "minecraft:fire"), 0.0);
                });
            });
        },
    );
}
