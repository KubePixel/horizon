#![cfg(test)]
//! `ItemPart::on_stop_using` and `ItemPart::can_continue_using` (NeoForge's
//! `IItemExtension.onStopUsing` and `canContinueUsing`).
use super::item_use::interact_vibration_tests::with_game;
use super::*;
use mod_api::{
    CanContinueUsingEvent, Host, ItemPart, OnStopUsingEvent, Registrar, RegistrationContext,
};
use std::sync::{Arc, Mutex};

type Heard = Arc<Mutex<Vec<(String, i32, bool)>>>;

/// Hears the golden apple's use end; a bow in its place counts as the same use.
#[derive(Clone)]
struct Apple(Heard);

#[mod_api::horizon_part]
impl ItemPart for Apple {
    fn on_stop_using(&self, _: &dyn Host, event: &mut OnStopUsingEvent<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((String::new(), event.time_left, event.entity.is_some()));
    }
}

#[derive(Clone)]
struct Bow;

#[mod_api::horizon_part]
impl ItemPart for Bow {
    fn can_continue_using(&self, _: &dyn Host, event: &mut CanContinueUsingEvent<'_>) {
        event.can_continue = true;
    }
}

struct Mod(Heard);

#[mod_api::__subscriptions]
impl mod_api::Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let apple = r.item_key("minecraft:golden_apple");
        r.item_part(apple, Apple(self.0.clone()));
        let bow = r.item_key("minecraft:bow");
        r.item_part(bow, Bow);
    }
}

#[test]
#[ignore = "daily"]
fn an_item_part_hears_the_use_end_and_can_keep_it_across_items() {
    crate::game::in_own_process(
        "game::use_item_parts_tests::an_item_part_hears_the_use_end_and_can_keep_it_across_items",
        isolated,
    );
}

fn isolated() {
    let heard = Heard::default();
    let mods: mod_api::Mods =
        vec![mod_api::ModEntry::new("use", Box::new(Mod(heard.clone())))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game("minecraft:golden_apple", |game| {
            game.creative = false;
            game.build_registries();
            game.screen = Screen::Playing;
            game.right = true;
            assert!(game.start_using_item());
            for _ in 0..5 {
                game.tick_using();
            }
            // The bow's part keeps the use across the swap: nothing ends it.
            *game.held_mut() = Some(ItemStack::new("minecraft:bow", 1));
            game.tick_using();
            assert!(game.using.is_some());
            assert!(heard.lock().unwrap().is_empty());
            // An apple back in hand, the button let go: the apple's part hears the end.
            *game.held_mut() = Some(ItemStack::new("minecraft:golden_apple", 1));
            game.right = false;
            game.tick_using();
            assert!(game.using.is_none());
        })
        .expect("prepared resources");
    });
    let heard = heard.lock().unwrap().clone();
    assert_eq!(heard.len(), 1, "{heard:?}");
    assert!(heard[0].1 > 0 && heard[0].1 < 32, "{heard:?}");
}
