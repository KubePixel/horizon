#![cfg(test)]
//! An item part replaces the item entity of its drops with a mob of its own
//! (`create_item_entity`); other items still spawn as items.
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::items::ItemStack;
use mod_api::{Hooks, Host, ItemPart, ModEntry, Registrar};

struct Living;
#[mod_api::horizon_part]
impl ItemPart for Living {
    fn create_item_entity(&self, _: &dyn Host, event: &mut mod_api::CreateItemEntityEvent<'_>) {
        *event.entity_type = Some("minecraft:cow".to_owned());
    }
}
struct Parts;
#[mod_api::__subscriptions]
impl Hooks for Parts {
    fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let key = r.item_key("minecraft:stick");
        r.item_part(key, Living);
    }
}

#[test]
#[ignore = "daily"]
fn an_item_part_spawns_its_own_mob_in_place_of_the_item_entity() {
    let mods: mod_api::Mods = vec![ModEntry::new("living", Box::new(Parts))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            let (mobs, items) = (game.mobs.len(), game.dropped.len());
            game.spawn_item_own(ItemStack::new("minecraft:stick", 1), [4.5, 64.0, 4.5], 10);
            assert_eq!(game.mobs.len(), mobs + 1, "a cow took the stick's place");
            assert_eq!(game.dropped.len(), items, "no item entity");
            game.spawn_item_own(ItemStack::new("minecraft:dirt", 1), [4.5, 64.0, 4.5], 10);
            assert_eq!(game.mobs.len(), mobs + 1);
            assert_eq!(game.dropped.len(), items + 1, "an item without a part drops");
        });
    });
}
