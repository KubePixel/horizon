#![cfg(test)]
//! A leather chestplate's `ItemPart` recolours its undyed layer and leaves its overlay out
//! (`armor_layer_tint`); other armour keeps vanilla's colours.
use horizon_client::items::ItemStack;
use mod_api::{ArmorLayerTintEvent, ClientHost, Hooks, ItemPart, Registrar, RegistrationContext};

struct Painted;
#[mod_api::horizon_part]
impl ItemPart for Painted {
    fn armor_layer_tint(&self, _: &dyn ClientHost, event: &mut ArmorLayerTintEvent<'_>) {
        event.tint = match event.layer {
            // The undyed leather brown arrives as 0xAARRGGBB.
            0 if event.tint == 0xFFA0_6540 => 0xFF11_2233,
            0 => event.tint,
            _ => 0,
        };
    }
}

struct Parts;
#[mod_api::__subscriptions]
impl Hooks for Parts {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let key = r.item_key("minecraft:leather_chestplate");
        r.item_part(key, Painted);
    }
}

#[test]
#[ignore = "daily"]
fn a_part_recolours_and_hides_its_armor_layers() {
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("paint", Box::new(Parts))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        crate::game::native_entity_refs::tests::with_game(|game| {
            let leather = ItemStack::new("minecraft:leather_chestplate", 1);
            let iron = ItemStack::new("minecraft:iron_chestplate", 1);
            // The renderer's byte order swaps red and blue.
            let undyed = Some(0xA0_6540);
            assert_eq!(
                game.armor_layer_color(undyed, Some(&leather), 0),
                Some(0xFF33_2211)
            );
            assert_eq!(game.armor_layer_color(None, Some(&leather), 1), None);
            assert_eq!(
                game.armor_layer_color(undyed, Some(&iron), 0),
                Some(0xFF40_65A0)
            );
            assert_eq!(
                game.armor_layer_color(None, Some(&iron), 1),
                Some(0xFFFF_FFFF)
            );
            // A mob wearing it: the leather layer in the part's colour, whatever the dye, and
            // no overlay layer.
            let kind = game
                .res
                .mob_types()
                .get("minecraft:zombie")
                .unwrap()
                .clone();
            let mut zombie = horizon_client::mobs::Mob::new(5, kind, Default::default(), 0.0);
            zombie
                .extra
                .equipment
                .set(horizon_items::equipment::CHEST, Some(leather.clone()));
            let worn = game.mob_armor_layers(&zombie);
            let chest = worn.armor[1].as_ref().expect("the chestplate's layers").layers.clone();
            assert_eq!(chest.len(), 1, "{chest:?}");
            let fixed = horizon_client::mobs::render::FIXED_ARMOR_TINT;
            assert_eq!(chest[0].1, Some(fixed | 0x11_2233));
            assert_eq!(
                horizon_client::mobs::render::armor_tint(chest[0].1, Some(&leather)),
                0xFF33_2211
            );
        });
    });
}

/// The compiled guest's part answers as the native one: the fixture attaches it beside its
/// observer.
#[test]
#[ignore = "needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD"]
fn a_compiled_guests_part_recolours_its_armor_layers() {
    crate::game::in_own_process(
        "game::native_hooks::armor_layer_tint_tests::a_compiled_guests_part_recolours_its_armor_layers",
        || {
            horizon_guest_stack::run_on_guest_stack(|| {
                const OBSERVER: &str = "wasm_armor_tint_observer";
                struct Observer;
                #[mod_api::__subscriptions]
                impl Hooks for Observer {}
                let mut mods =
                    crate::game::block_entity_tick_reply_tests::wasm_mods_with(&[OBSERVER]);
                mods.push(mod_api::ModEntry::new(OBSERVER, Box::new(Observer)));
                let mods: mod_api::Mods = mods.into();
                mod_platform::testing::with_mods(mods.clone(), || {
                    crate::game::api_values::install_parts(&mods).unwrap();
                    crate::game::native_entity_refs::tests::with_game(|game| {
                        let leather = ItemStack::new("minecraft:leather_chestplate", 1);
                        let undyed = Some(0xA0_6540);
                        assert_eq!(
                            game.armor_layer_color(undyed, Some(&leather), 0),
                            Some(0xFF33_2211)
                        );
                        assert_eq!(game.armor_layer_color(None, Some(&leather), 1), None);
                    });
                });
            })
        },
    );
}
