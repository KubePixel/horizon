#![cfg(test)]
//! `BlockPart::client_falling_tick` (`IFallableExtension.fallingTick` on a client copy).
use crate::game::{native_entity_refs::tests::with_game, *};
use mod_api::{BlockPart, ClientFallingTickEvent, ClientHost, Hooks, ModEntry, Registrar};
use std::sync::{Arc, Mutex};

type Heard = Arc<Mutex<Vec<(BlockPos, [f64; 3], [f64; 3])>>>;
struct Listener(Heard);
#[mod_api::horizon_part]
impl BlockPart for Listener {
    fn client_falling_tick(&self, _: &mut dyn ClientHost, event: &mut ClientFallingTickEvent) {
        self.0
            .lock()
            .unwrap()
            .push((event.pos, event.position, event.velocity));
    }
}
struct Register(Heard);
#[mod_api::__subscriptions]
impl Hooks for Register {
    fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let block = r.block_key("minecraft:sand");
        r.block_part(block, Listener(self.0.clone()));
    }
}

/// A client copy of a sand block still in the air tells sand's part its block, position and
/// velocity; a stone copy tells nobody.
#[test]
#[ignore = "daily"]
fn a_block_part_hears_the_client_copy_of_a_falling_block() {
    let heard = Heard::default();
    let mods: mod_api::Mods = vec![ModEntry::new("fall", Box::new(Register(heard.clone())))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            let registry = game.pack.assets.registry;
            let sand = registry.default_state("minecraft:sand").unwrap();
            let stone = registry.default_state("minecraft:stone").unwrap();
            game.client_falling_ticked(stone, [0.5, 70.5, 0.5], [0.0; 3]);
            game.client_falling_ticked(sand, [1.5, 70.25, -0.5], [0.0, -0.04, 0.0]);
            assert_eq!(
                *heard.lock().unwrap(),
                vec![(
                    BlockPos::new(1, 70, -1),
                    [1.5, 70.25, -0.5],
                    [0.0, -0.04, 0.0]
                )]
            );
        });
    });
}
