#![cfg(test)]
//! An iron chestplate's `ItemPart` draws its first layer with another equipment texture
//! (`armor_layer_texture`); an answer the atlas lacks, and other armour, keep their own.
use horizon_client::items::ItemStack;
use mod_api::{
    ArmorLayerTextureEvent, ClientHost, Hooks, Identifier, ItemPart, Registrar, RegistrationContext,
};

struct Ruby;
#[mod_api::horizon_part]
impl ItemPart for Ruby {
    fn armor_layer_texture(&self, _: &dyn ClientHost, event: &mut ArmorLayerTextureEvent<'_>) {
        assert_eq!(
            event.texture.to_string(),
            "minecraft:entity/equipment/humanoid/iron"
        );
        let to = if event.layer == 0 {
            "ruby:entity/equipment/humanoid/ruby"
        } else {
            "ruby:entity/equipment/humanoid/missing"
        };
        *event.texture = Identifier::parse(to).unwrap();
    }
}

struct Parts;
#[mod_api::__subscriptions]
impl Hooks for Parts {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let key = r.item_key("minecraft:iron_chestplate");
        r.item_part(key, Ruby);
    }
}

#[test]
#[ignore = "daily"]
fn a_part_draws_its_armor_layer_with_another_texture() {
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("ruby", Box::new(Parts))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        crate::game::native_entity_refs::tests::with_game(|game| {
            game.gui.atlas.sprites.insert(
                "ruby:entity/equipment/humanoid/ruby".into(),
                horizon_client::hud::Rect {
                    u0: 0.0,
                    v0: 0.0,
                    u1: 0.5,
                    v1: 0.5,
                    w: 64,
                    h: 32,
                },
            );
            let iron = ItemStack::new("minecraft:iron_chestplate", 1);
            let gold = ItemStack::new("minecraft:golden_chestplate", 1);
            let own = "entity/equipment/humanoid/iron";
            assert_eq!(
                game.armor_layer_texture(&iron, 0, own).as_deref(),
                Some("ruby:entity/equipment/humanoid/ruby")
            );
            assert_eq!(
                game.armor_layer_texture(&iron, 1, own),
                None,
                "not in the atlas"
            );
            assert_eq!(
                game.armor_layer_texture(&gold, 0, "entity/equipment/humanoid/gold"),
                None
            );
        });
    });
}

#[test]
#[ignore = "needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD"]
fn a_compiled_guests_part_draws_its_armor_layer_with_another_texture() {
    crate::game::in_own_process(
        "game::native_hooks::armor_layer_texture_tests::a_compiled_guests_part_draws_its_armor_layer_with_another_texture",
        || {
            horizon_guest_stack::run_on_guest_stack(|| {
                const OBSERVER: &str = "wasm_armor_texture_observer";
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
                        game.gui.atlas.sprites.insert(
                            "ruby:entity/equipment/humanoid/ruby".into(),
                            horizon_client::hud::Rect {
                                u0: 0.0,
                                v0: 0.0,
                                u1: 0.5,
                                v1: 0.5,
                                w: 64,
                                h: 32,
                            },
                        );
                        let iron = ItemStack::new("minecraft:iron_chestplate", 1);
                        let gold = ItemStack::new("minecraft:golden_chestplate", 1);
                        let own = "entity/equipment/humanoid/iron";
                        assert_eq!(
                            game.armor_layer_texture(&iron, 0, own).as_deref(),
                            Some("ruby:entity/equipment/humanoid/ruby")
                        );
                        assert_eq!(game.armor_layer_texture(&iron, 1, own), None);
                        assert_eq!(
                            game.armor_layer_texture(&gold, 0, "entity/equipment/humanoid/gold"),
                            None
                        );
                    });
                });
            })
        },
    );
}
