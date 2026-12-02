#![cfg(test)]
//! A mod drawing an effect's HUD icon itself (`effect_hud_icon`) is asked in the icon's square
//! and keeps vanilla's sprite out; the other effects keep theirs.
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::{effects::EffectInstance, hud::HudBatch};
use mod_api::{ClientHost, EffectHudIconEvent, Flow, Hooks, ModEntry};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

static ASKED: Mutex<Vec<(String, [i32; 4], bool)>> = Mutex::new(Vec::new());
static CANCEL: AtomicBool = AtomicBool::new(false);

struct Icons;
#[mod_api::__subscriptions]
impl Hooks for Icons {
    fn effect_hud_icon(&self, _: &dyn ClientHost, event: &mut EffectHudIconEvent<'_>) -> Flow {
        let mine = event.effect == "minecraft:speed";
        ASKED.lock().unwrap().push((
            event.effect.to_owned(),
            [event.x, event.y, event.width, event.height],
            event.alpha == 1.0,
        ));
        if mine && CANCEL.load(Ordering::Relaxed) {
            let (x, y) = (event.x as f32, event.y as f32);
            event.draw.fill([x, y, x + 18.0, y + 18.0], 0xFF20_8040);
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}

#[test]
#[ignore = "daily"]
fn a_mod_draws_its_effects_hud_icon_in_place() {
    let mods = vec![ModEntry::new("icons", Box::new(Icons))];
    mod_platform::testing::with_mods(mods.into(), || {
        with_game(|game| {
            game.potions.effects.list = vec![
                EffectInstance::new("speed", 1000, 0),
                EffectInstance::new("poison", 1000, 0),
            ];
            let drawn = |game: &mut crate::game::Game<'_>| {
                let mut batch = HudBatch::new([320, 240], game.settings.gui_scale_inputs());
                game.draw_effect_icons(&mut batch);
                (batch.width as i32, batch.vertices.len())
            };
            let (width, vanilla) = drawn(game);
            let mut asked = std::mem::take(&mut *ASKED.lock().unwrap());
            asked.sort();
            // Speed is beneficial (top row), poison harmful (the row under it).
            assert_eq!(
                asked,
                [
                    (
                        "minecraft:poison".to_owned(),
                        [width - 25 + 3, 27 + 3, 18, 18],
                        true
                    ),
                    (
                        "minecraft:speed".to_owned(),
                        [width - 25 + 3, 1 + 3, 18, 18],
                        true
                    ),
                ]
            );
            // Cancelled, speed's square is the mod's to draw, into the HUD's own batch.
            CANCEL.store(true, Ordering::Relaxed);
            let (_, cancelled) = drawn(game);
            assert!(
                cancelled > vanilla,
                "the mod's fill: {cancelled} > {vanilla}"
            );
        });
    });
}

#[test]
#[ignore = "needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD"]
fn a_compiled_guest_draws_its_effects_hud_icon_in_place() {
    crate::game::in_own_process(
        "game::native_hooks::effect_hud_icon_tests::a_compiled_guest_draws_its_effects_hud_icon_in_place",
        || {
            horizon_guest_stack::run_on_guest_stack(|| {
                let count = std::cell::Cell::new(0);
                let drawn = || {
                    with_game(|game| {
                        game.potions.effects.list = vec![
                            EffectInstance::new("speed", 1000, 0),
                            EffectInstance::new("poison", 1000, 0),
                        ];
                        let mut batch = HudBatch::new([320, 240], game.settings.gui_scale_inputs());
                        game.draw_effect_icons(&mut batch);
                        count.set(batch.vertices.len());
                    });
                    count.get()
                };
                let vanilla = mod_platform::testing::with_mods(Vec::new().into(), &drawn);
                let mods: mod_api::Mods =
                    crate::game::block_entity_tick_reply_tests::wasm_mods_with(&[]).into();
                // The guest cancels speed's sprite and fills its square instead.
                let guest = mod_platform::testing::with_mods(mods, &drawn);
                assert!(guest > vanilla, "the guest's fill: {guest} > {vanilla}");
            })
        },
    );
}
