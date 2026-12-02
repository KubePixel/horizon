#![cfg(test)]
//! A block part drawing its own mining crumb and break burst (`add_hit_effects`,
//! `add_destroy_effects`) keeps vanilla's particles out; other blocks keep theirs.
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::chunk::Chunk;
use mod_api::{
    AddDestroyEffectsEvent, AddHitEffectsEvent, BlockPart, BlockPos, ClientHost, Direction, Flow,
    Hooks, ModEntry, Registrar,
};
use std::sync::{Arc, Mutex};

type Seen = Arc<Mutex<Vec<(&'static str, BlockPos)>>>;
struct Own(Seen);
#[mod_api::horizon_part]
impl BlockPart for Own {
    fn add_hit_effects(&self, _: &mut dyn ClientHost, event: &mut AddHitEffectsEvent) -> Flow {
        assert_eq!(event.face, Direction::West);
        self.0.lock().unwrap().push(("hit", event.pos));
        Flow::Cancel
    }
    fn add_destroy_effects(
        &self,
        _: &mut dyn ClientHost,
        event: &mut AddDestroyEffectsEvent,
    ) -> Flow {
        self.0.lock().unwrap().push(("destroy", event.pos));
        Flow::Cancel
    }
}
struct Register(Seen);
#[mod_api::__subscriptions]
impl Hooks for Register {
    fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let block = r.block_key("minecraft:glass");
        r.block_part(block, Own(self.0.clone()));
    }
}

#[test]
#[ignore = "daily"]
fn a_part_replaces_its_blocks_hit_and_destroy_particles() {
    let seen = Seen::default();
    let mods = vec![ModEntry::new("own", Box::new(Register(seen.clone())))];
    mod_platform::testing::with_mods(mods.into(), || {
        with_game(|game| {
            game.world
                .chunks
                .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
            let registry = game.pack.assets.registry;
            let stone = registry.default_state("minecraft:stone").unwrap();
            let glass = registry.default_state("minecraft:glass").unwrap();
            let pos = [5, 63, 4];
            for state in [stone, glass] {
                game.world.set(pos[0], pos[1], pos[2], state).unwrap();
                let handled = state == glass;
                assert_eq!(
                    game.block_hit_effects_handled(state, pos, [-1, 0, 0]),
                    handled
                );
                assert_eq!(game.block_destroy_effects_handled(state, pos), handled);
            }
            // The particle paths ask the part, then leave vanilla's particles out.
            seen.lock().unwrap().clear();
            game.particles.clear();
            game.crack_particle(pos, [-1, 0, 0], glass);
            game.destroy_particles(pos, glass);
            assert_eq!(game.particles.len(), 0);
            let at = BlockPos::new(5, 63, 4);
            assert_eq!(*seen.lock().unwrap(), [("hit", at), ("destroy", at)]);
        });
    });
}

#[test]
#[ignore = "needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD"]
fn a_compiled_guests_part_replaces_its_blocks_hit_and_destroy_particles() {
    crate::game::in_own_process(
        "game::native_hooks::add_hit_effects_tests::a_compiled_guests_part_replaces_its_blocks_hit_and_destroy_particles",
        || {
            horizon_guest_stack::run_on_guest_stack(|| {
                const OBSERVER: &str = "wasm_hit_effects_observer";
                struct Observer;
                #[mod_api::__subscriptions]
                impl mod_api::Hooks for Observer {}
                let mut mods =
                    crate::game::block_entity_tick_reply_tests::wasm_mods_with(&[OBSERVER]);
                mods.push(mod_api::ModEntry::new(OBSERVER, Box::new(Observer)));
                let mods: mod_api::Mods = mods.into();
                mod_platform::testing::with_mods(mods.clone(), || {
                    crate::game::api_values::install_parts(&mods).unwrap();
                    with_game(|game| {
                        game.world
                            .chunks
                            .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
                        let registry = game.pack.assets.registry;
                        let stone = registry.default_state("minecraft:stone").unwrap();
                        let glass = registry.default_state("minecraft:glass").unwrap();
                        let pos = [5, 63, 4];
                        for state in [stone, glass] {
                            game.world.set(pos[0], pos[1], pos[2], state).unwrap();
                            let handled = state == glass;
                            assert_eq!(
                                game.block_hit_effects_handled(state, pos, [-1, 0, 0]),
                                handled
                            );
                            assert_eq!(game.block_destroy_effects_handled(state, pos), handled);
                        }
                        game.particles.clear();
                        game.crack_particle(pos, [-1, 0, 0], glass);
                        game.destroy_particles(pos, glass);
                        assert_eq!(game.particles.len(), 0);
                    });
                });
            })
        },
    );
}
