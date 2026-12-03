#![cfg(test)]
//! `/item modify`, a loot function and a crafting result store their damage through the item's
//! `set_damage` parts, as the wear writes do.
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::items::ItemStack;
use mod_api::{Hooks, ItemPart, ModEntry, Registrar};

struct Capped;
#[mod_api::horizon_part]
impl ItemPart for Capped {
    fn set_damage(&self, _: &dyn mod_api::Host, event: &mut mod_api::SetDamageEvent<'_>) {
        event.damage = event.damage.min(3);
    }
}
struct Parts;
#[mod_api::__subscriptions]
impl Hooks for Parts {
    fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        for item in ["minecraft:iron_sword"] {
            let key = r.item_key(item);
            r.item_part(key, Capped);
        }
    }
}

#[test]
#[ignore = "daily"]
fn item_modify_loot_and_crafting_damage_writes_ask_the_parts() {
    let mods: mod_api::Mods = vec![ModEntry::new("capped", Box::new(Parts))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            // `/item modify`: set_damage 0 wears the piece out, the part caps it at 3.
            game.build_registries();
            game.ui.registries.permission = 4;
            game.run_command("item replace entity @s container.0 with minecraft:iron_sword");
            game.run_command(
                "item modify entity @s container.0 {function:\"minecraft:set_damage\",damage:0}",
            );
            assert_eq!(game.inventory[0].as_ref().unwrap().damage, 3);

            // A loot function's write, through the executable's callback.
            let loot = |item: &str| horizon_world::loot::LootStack {
                item: item.into(),
                count: 1,
                damage: 0,
                enchantments: Vec::new(),
                potion: None,
                map: false,
                exploration: None,
                ominous_amplifier: None,
                stew_effects: Vec::new(),
                names: Vec::new(),
                components: Vec::new(),
            };
            let ask = crate::game::api_values::dispatch_loot_set_damage;
            assert_eq!(ask(&loot("minecraft:iron_sword"), 100, 250), 3);
            assert_eq!(ask(&loot("minecraft:iron_axe"), 100, 250), 100, "no part");

            // A crafting result's write.
            let ask = crate::game::native_item_menu_parts::crafting_set_damage;
            let context = &*game.loop_context;
            let sword = ItemStack::new("minecraft:iron_sword", 1);
            assert_eq!(ask(context, &sword, 100, 250), 3);
            let axe = ItemStack::new("minecraft:iron_axe", 1);
            assert_eq!(ask(context, &axe, 100, 250), 100);
        });
    });
}
