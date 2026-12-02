#![cfg(test)]
//! A block part playing its block's break sound itself (`play_break_sound`) keeps vanilla's
//! silent; other blocks keep theirs.
use crate::game::native_entity_refs::tests::with_game;
use mod_api::{
    BlockPart, BlockPos, ClientHost, Flow, Hooks, ModEntry, PlayBreakSoundEvent, Registrar,
};
use std::sync::{Arc, Mutex};

type Heard = Arc<Mutex<Vec<BlockPos>>>;
struct Own(Heard);
#[mod_api::horizon_part]
impl BlockPart for Own {
    fn play_break_sound(&self, _: &mut dyn ClientHost, event: &mut PlayBreakSoundEvent) -> Flow {
        self.0.lock().unwrap().push(event.pos);
        Flow::Cancel
    }
}
struct Register(Heard);
#[mod_api::__subscriptions]
impl Hooks for Register {
    fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let block = r.block_key("minecraft:glass");
        r.block_part(block, Own(self.0.clone()));
    }
}

#[test]
#[ignore = "daily"]
fn a_part_replaces_its_blocks_break_sound() {
    let heard = Heard::default();
    let mods = vec![ModEntry::new("own", Box::new(Register(heard.clone())))];
    mod_platform::testing::with_mods(mods.into(), || {
        with_game(|game| {
            let registry = game.pack.assets.registry;
            let stone = registry.default_state("minecraft:stone").unwrap();
            let glass = registry.default_state("minecraft:glass").unwrap();
            for (state, vanilla) in [(stone, true), (glass, false)] {
                game.audio.capture = Some(Vec::new());
                game.play_break_sound([5, 63, 4], state);
                let played = game.audio.capture.take().unwrap();
                assert_eq!(played.len(), usize::from(vanilla));
                if vanilla {
                    assert_eq!(played[0].event, "minecraft:block.stone.break");
                }
            }
            assert_eq!(*heard.lock().unwrap(), [BlockPos::new(5, 63, 4)]);
        });
    });
}

#[test]
#[ignore = "needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD"]
fn a_compiled_guests_part_replaces_its_blocks_break_sound() {
    crate::game::in_own_process(
        "game::native_hooks::play_break_sound_tests::a_compiled_guests_part_replaces_its_blocks_break_sound",
        || {
            horizon_guest_stack::run_on_guest_stack(|| {
                const OBSERVER: &str = "wasm_play_break_sound_observer";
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
                        let registry = game.pack.assets.registry;
                        let stone = registry.default_state("minecraft:stone").unwrap();
                        let glass = registry.default_state("minecraft:glass").unwrap();
                        for (state, vanilla) in [(stone, true), (glass, false)] {
                            game.audio.capture = Some(Vec::new());
                            game.play_break_sound([5, 63, 4], state);
                            let played = game.audio.capture.take().unwrap();
                            assert_eq!(played.len(), usize::from(vanilla));
                        }
                    });
                });
            })
        },
    );
}
