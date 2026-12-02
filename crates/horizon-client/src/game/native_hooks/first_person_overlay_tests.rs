#![cfg(test)]
//! A worn item's `ItemPart` draws over the first-person view (`first_person_overlay`), only in
//! first person, with the slot it is worn in.
use horizon_client::{hud::HudBatch, items::ItemStack};
use mod_api::{
    ClientHost, FirstPersonOverlayEvent, Hooks, ItemPart, Registrar, RegistrationContext,
};
use std::sync::Mutex;

static SLOTS: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Visor;
#[mod_api::horizon_part]
impl ItemPart for Visor {
    fn first_person_overlay(&self, _: &dyn ClientHost, event: &mut FirstPersonOverlayEvent<'_>) {
        SLOTS.lock().unwrap().push(event.slot.to_owned());
        event.draw.fill([0.0, 0.0, 10.0, 10.0], 0x8000_0000);
    }
}

struct Parts;
#[mod_api::__subscriptions]
impl Hooks for Parts {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let key = r.item_key("minecraft:iron_helmet");
        r.item_part(key, Visor);
    }
}

#[test]
#[ignore = "daily"]
fn a_worn_items_part_draws_over_the_first_person_view() {
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("visor", Box::new(Parts))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        crate::game::native_entity_refs::tests::with_game(|game| {
            game.armor[0] = Some(ItemStack::new("minecraft:iron_helmet", 1));
            game.armor[1] = Some(ItemStack::new("minecraft:iron_chestplate", 1));
            let mut batch = HudBatch::new([854, 480], game.settings.gui_scale_inputs());
            assert!(game.camera_type.is_first_person());
            game.draw_first_person_overlays(&mut batch);
            assert_eq!(*SLOTS.lock().unwrap(), ["head"]);
            assert!(!batch.vertices.is_empty(), "the part's drawing");
            // Not through the player's own eyes: nothing over the view.
            game.camera_type = horizon_client::camera::CameraType::ThirdPersonBack;
            game.draw_first_person_overlays(&mut batch);
            assert_eq!(SLOTS.lock().unwrap().len(), 1);
        });
    });
}
