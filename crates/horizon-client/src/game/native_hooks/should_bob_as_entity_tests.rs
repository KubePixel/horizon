#![cfg(test)]
//! A stick's `ItemPart` keeps a dropped stick from bobbing and spreading
//! (`IClientItemExtensions.shouldBobAsEntity` / `shouldSpreadAsEntity`); other items keep both.
use horizon_client::items::ItemStack;
use mod_api::{
    ClientHost, Hooks, ItemPart, Registrar, RegistrationContext, ShouldBobAsEntityEvent,
    ShouldSpreadAsEntityEvent,
};

struct Still;
#[mod_api::horizon_part]
impl ItemPart for Still {
    fn should_bob_as_entity(&self, _: &dyn ClientHost, event: &mut ShouldBobAsEntityEvent<'_>) {
        assert_eq!(event.stack.count(), 3);
        event.bob = false;
    }
    fn should_spread_as_entity(
        &self,
        _: &dyn ClientHost,
        event: &mut ShouldSpreadAsEntityEvent<'_>,
    ) {
        event.spread = false;
    }
}

struct Parts;
#[mod_api::__subscriptions]
impl Hooks for Parts {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let key = r.item_key("minecraft:stick");
        r.item_part(key, Still);
    }
}

#[test]
#[ignore = "daily"]
fn a_part_keeps_its_dropped_item_still_and_single() {
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("still", Box::new(Parts))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        crate::game::native_entity_refs::tests::with_game(|game| {
            let stick = ItemStack::new("minecraft:stick", 3);
            let stone = ItemStack::new("minecraft:stone", 3);
            assert_eq!(game.dropped_item_bob_and_spread(&stick), (false, false));
            assert_eq!(game.dropped_item_bob_and_spread(&stone), (true, true));
        });
    });
}

#[test]
#[ignore = "needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD"]
fn a_compiled_guests_part_keeps_its_dropped_item_still_and_single() {
    crate::game::in_own_process(
        "game::native_hooks::should_bob_as_entity_tests::a_compiled_guests_part_keeps_its_dropped_item_still_and_single",
        || {
            horizon_guest_stack::run_on_guest_stack(|| {
                const OBSERVER: &str = "wasm_bob_as_entity_observer";
                struct Observer;
                #[mod_api::__subscriptions]
                impl mod_api::Hooks for Observer {}
                let mut mods =
                    crate::game::block_entity_tick_reply_tests::wasm_mods_with(&[OBSERVER]);
                mods.push(mod_api::ModEntry::new(OBSERVER, Box::new(Observer)));
                let mods: mod_api::Mods = mods.into();
                mod_platform::testing::with_mods(mods.clone(), || {
                    crate::game::api_values::install_parts(&mods).unwrap();
                    crate::game::native_entity_refs::tests::with_game(|game| {
                        let stick = ItemStack::new("minecraft:stick", 3);
                        let stone = ItemStack::new("minecraft:stone", 3);
                        assert_eq!(game.dropped_item_bob_and_spread(&stick), (false, false));
                        assert_eq!(game.dropped_item_bob_and_spread(&stone), (true, true));
                    });
                });
            })
        },
    );
}
