#![cfg(test)]
//! `ItemPart::can_walk_on_powdered_snow` (NeoForge's `IItemExtension.canWalkOnPowderedSnow`).
use super::Game;
use horizon_client::items::ItemStack;
use mod_api::{CanWalkOnPowderedSnowEvent, Hooks, Host, ItemPart, Registrar, RegistrationContext};

/// Sets every answer to `walks`.
#[derive(Clone)]
struct Boots(bool);

#[mod_api::horizon_part]
impl ItemPart for Boots {
    fn can_walk_on_powdered_snow(&self, _: &dyn Host, event: &mut CanWalkOnPowderedSnowEvent<'_>) {
        event.walks = self.0;
    }
}

struct Mod;

#[mod_api::__subscriptions]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let iron = r.item_key("minecraft:iron_boots");
        r.item_part(iron, Boots(true));
        let leather = r.item_key("minecraft:leather_boots");
        r.item_part(leather, Boots(false));
    }
}

#[test]
#[ignore = "daily"]
fn boot_parts_decide_whether_a_player_walks_on_powder_snow() {
    crate::game::in_own_process(
        "game::powder_snow_boots_tests::boot_parts_decide_whether_a_player_walks_on_powder_snow",
        isolated,
    );
}

fn isolated() {
    use crate::game::native_entity_refs::tests::with_game;
    let feet = |item: &str| -> [Option<ItemStack>; 4] { [None, None, None, Some(ItemStack::new(item, 1))] };
    // Without parts: vanilla's leather boots only.
    with_game(|game: &mut Game<'_>| {
        assert!(game.feet_walk_on_powder_snow(&feet("minecraft:leather_boots"), 0));
        assert!(!game.feet_walk_on_powder_snow(&feet("minecraft:iron_boots"), 0));
        assert!(!game.feet_walk_on_powder_snow(&[None, None, None, None], 0));
    });
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("boots", Box::new(Mod))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game: &mut Game<'_>| {
            assert!(game.feet_walk_on_powder_snow(&feet("minecraft:iron_boots"), 0));
            assert!(!game.feet_walk_on_powder_snow(&feet("minecraft:leather_boots"), 0));
            assert!(!game.feet_walk_on_powder_snow(&feet("minecraft:golden_boots"), 0));
        });
    });
}
