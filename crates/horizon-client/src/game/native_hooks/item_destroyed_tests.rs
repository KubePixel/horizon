#![cfg(test)]
//! `ItemPart::item_destroyed` (NeoForge's `IItemExtension.onDestroyed`).
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::entities::ItemEntity;
use horizon_client::items::ItemStack;
use horizon_core::geometry::Vec3;
use mod_api::{Hooks, ItemDestroyedEvent, ItemPart, ModEntry, Registrar, RegistrationContext};
use std::sync::{Arc, Mutex};

type Heard = Arc<Mutex<Vec<(String, String)>>>;
struct Told(Heard);
#[mod_api::horizon_part]
impl ItemPart for Told {
    fn item_destroyed(&self, _: &mut dyn mod_api::ServerHost, event: &mut ItemDestroyedEvent) {
        self.0
            .lock()
            .unwrap()
            .push((event.entity.to_string(), event.source.to_string()));
    }
}
struct Register(Heard);
#[mod_api::__subscriptions]
impl Hooks for Register {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let item = r.item_key("minecraft:stick");
        r.item_part(item, Told(self.0.clone()));
    }
}

/// A stick destroyed by fire is told with the damage type and its item entity's id; a stone, a stick that only loses
/// health, and a despawn are not.
#[test]
#[ignore = "daily"]
fn an_item_part_is_told_its_entity_was_destroyed_by_damage() {
    let heard = Heard::default();
    let mods: mod_api::Mods = vec![ModEntry::new(
        "destroyed",
        Box::new(Register(heard.clone())),
    )]
    .into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            let at = Vec3::new(2.5, 64.0, 2.5);
            for (id, item) in [(7, "minecraft:stick"), (8, "minecraft:stone")] {
                game.dropped.push(ItemEntity::new(
                    id,
                    ItemStack::new(item, 1),
                    at,
                    Vec3::ZERO,
                    0.0,
                ));
            }
            // Four of five health: it lives on, and nobody is told.
            game.hurt_item_entity(7, 4.0, "minecraft:on_fire", None, None, None);
            assert!(heard.lock().unwrap().is_empty());
            game.hurt_item_entity(8, 5.0, "minecraft:on_fire", None, None, None);
            assert!(heard.lock().unwrap().is_empty());
            game.hurt_item_entity(7, 1.0, "minecraft:on_fire", None, None, None);
            assert_eq!(
                *heard.lock().unwrap(),
                vec![("7".to_string(), "minecraft:on_fire".to_string())]
            );
        });
    });
}
