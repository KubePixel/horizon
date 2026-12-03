#![cfg(test)]
//! `BlockPart::is_burning` for a dropped item (`Entity.applyEffectsFromBlocks` in its own tick).
use crate::game::native_machines::tests::server_game;
use horizon_client::items::ItemStack;
use horizon_client::motion::PlayerMotion;
use horizon_core::geometry::Vec3;
use mod_api::{BlockPart, Hooks, IsBurningEvent, ModEntry, Registrar, RegistrationContext};

struct Burns;
#[mod_api::horizon_part]
impl BlockPart for Burns {
    fn is_burning(&self, _: &dyn mod_api::LoopContext, event: &mut IsBurningEvent) {
        event.burning = true;
    }
}
struct Register;
#[mod_api::__subscriptions]
impl Hooks for Register {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let stone = r.block_key("minecraft:stone");
        r.block_part(stone, Burns);
    }
}

/// An item inside a block whose part says it burns is set on fire and hurt as fire does; one in
/// the same block without the part is not.
#[test]
#[ignore = "daily"]
fn a_block_part_can_burn_a_dropped_item() {
    crate::game::in_own_process(
        "game::native_hooks::is_burning_items_tests::a_block_part_can_burn_a_dropped_item",
        || {
            let burn = || {
                let mut game = server_game();
                game.player =
                    Some(PlayerMotion::new(game.motion, Vec3::new(8.5, 70.0, 8.5)).unwrap());
                game.update_chunk_tickets();
                let stone = game
                    .pack
                    .assets
                    .registry
                    .default_state("minecraft:stone")
                    .unwrap();
                game.world.set(10, 70, 8, stone).unwrap();
                game.spawn_item(
                    ItemStack::new("minecraft:oak_planks", 1),
                    [10.5, 70.0, 8.5],
                    [0.0; 3],
                    0,
                );
                game.ticked_entities_through = u32::MAX;
                game.tick_items();
                game.dropped[0].fire_ticks > 0
            };
            assert!(!burn());
            let mods: mod_api::Mods = vec![ModEntry::new("burn", Box::new(Register))].into();
            mod_platform::testing::with_mods(mods.clone(), || {
                crate::game::api_values::install_parts(&mods).unwrap();
                assert!(burn());
            });
        },
    );
}
