#![cfg(test)]
//! `ItemPart::glide_damage` (NeoForge's `IItemExtension.onGlideDamage`).
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::items::ItemStack;
use mod_api::{GlideDamageEvent, Hooks, ItemPart, ModEntry, Registrar, RegistrationContext};
use std::sync::{Arc, Mutex};

type Heard = Arc<Mutex<Vec<(String, u32, bool)>>>;
/// Replaces the glide damage with `to`.
struct Replace(u32, Heard);
#[mod_api::horizon_part]
impl ItemPart for Replace {
    fn glide_damage(&self, _: &mut dyn mod_api::ServerHost, event: &mut GlideDamageEvent) {
        self.1
            .lock()
            .unwrap()
            .push((event.slot.to_string(), event.damage, event.entity.is_some()));
        event.damage = self.0;
    }
}
struct Register(u32, Heard);
#[mod_api::__subscriptions]
impl Hooks for Register {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let item = r.item_key("minecraft:elytra");
        r.item_part(item, Replace(self.0, self.1.clone()));
    }
}

/// The damage of one glide wear to an elytra in the chest slot, with a part replacing the points
/// with `to` (`None`: no part).
fn worn(to: Option<u32>) -> (u32, Vec<(String, u32, bool)>) {
    let heard = Heard::default();
    let mods: mod_api::Mods = match to {
        Some(to) => vec![ModEntry::new(
            "glide",
            Box::new(Register(to, heard.clone())),
        )],
        None => vec![],
    }
    .into();
    let mut damage = 0;
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            game.armor[1] = Some(ItemStack::new("minecraft:elytra", 1));
            game.wear_glider(1);
            damage = game.armor[1].as_ref().unwrap().damage;
        });
    });
    let heard = heard.lock().unwrap().clone();
    (damage, heard)
}

#[test]
#[ignore = "daily"]
fn an_item_part_replaces_or_cancels_its_glide_damage() {
    crate::game::in_own_process(
        "game::native_hooks::glide_damage_tests::an_item_part_replaces_or_cancels_its_glide_damage",
        || {
            assert_eq!(worn(None), (1, vec![]));
            assert_eq!(worn(Some(0)), (0, vec![("chest".to_string(), 1, true)]));
            assert_eq!(worn(Some(3)), (3, vec![("chest".to_string(), 1, true)]));
        },
    );
}
