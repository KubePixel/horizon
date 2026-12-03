#![cfg(test)]
//! An item part answers what the engine stores as a stack's damage (`set_damage`): every write
//! goes through `set_stack_damage`, wear included; items without a part store what was asked.
use crate::game::durability::Wearer;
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
        let key = r.item_key("minecraft:iron_sword");
        r.item_part(key, Capped);
    }
}

#[test]
#[ignore = "daily"]
fn an_item_part_replaces_the_damage_the_engine_stores() {
    let mods: mod_api::Mods = vec![ModEntry::new("capped", Box::new(Parts))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            let mut sword = ItemStack::new("minecraft:iron_sword", 1);
            game.set_stack_damage(&mut sword, 100);
            assert_eq!(sword.damage, 3);
            let mut axe = ItemStack::new("minecraft:iron_axe", 1);
            game.set_stack_damage(&mut axe, 100);
            assert_eq!(axe.damage, 100, "no part: stored as asked");
            // Wear goes through the same funnel.
            let sword = ItemStack::new("minecraft:iron_sword", 1);
            let (worn, _) = game.damage_stack_worn(&sword, 10, Wearer::Nobody);
            assert_eq!(worn.unwrap().damage, 3);
        });
    });
}
