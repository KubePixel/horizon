//! `menu_button_clicked` and `menu_set_data` on a blockless mod menu: a button id sent by the
//! client reaches the menu type's part only for the player's open menu, a spectator's or
//! another window's press never does, and the part can write the menu's data slots.

use horizon_client::{
    containers::ModMenuType,
    lan::menu::{Slots, asks_still_valid},
};
use horizon_protocol::packets::play::{ContainerButtonClick, Serverbound};
use mod_api::{Hooks, MenuPart, ModEntry, Mods, Registrar};
use std::sync::Mutex;

/// What the part heard: (player, window, id), and what its data writes answered.
static HEARD: Mutex<Vec<(u128, i32, i32)>> = Mutex::new(Vec::new());
static WROTE: Mutex<Vec<bool>> = Mutex::new(Vec::new());

struct Panel;
#[mod_api::horizon_part]
impl MenuPart for Panel {
    fn menu_button_clicked(
        &self,
        host: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::MenuButtonClickedEvent<'_>,
    ) {
        assert_eq!(event.menu, "test:panel");
        HEARD
            .lock()
            .unwrap()
            .push((event.player, event.window, event.id));
        let mut wrote = WROTE.lock().unwrap();
        wrote.push(host.menu_set_data(event.player, event.window, 1, event.id as i16));
        // Past the type's two data slots, and another window: refused.
        wrote.push(host.menu_set_data(event.player, event.window, 2, 1));
        wrote.push(host.menu_set_data(event.player, event.window + 1, 0, 1));
    }
}
struct Mod;
#[mod_api::__subscriptions]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        r.menu_part("test:panel", Panel);
    }
}

#[test]
#[ignore = "daily"]
fn a_button_id_reaches_the_menu_part_of_a_blockless_menu_and_it_can_write_data() {
    let mods: Mods = vec![ModEntry::new("panel", Box::new(Mod))].into();
    crate::game::api_values::install_parts(&mods).unwrap();
    crate::entry::install_client_hooks();
    let panel: &'static ModMenuType = Box::leak(Box::new(ModMenuType {
        id: "test:panel",
        slots: 27,
        data_slots: 2,
        results: Vec::new(),
        crafting: None,
        links: None,
    }));
    mod_platform::testing::with_mods(mods, || {
        super::super::native_guest_turn_tests::with_guests(|game| {
            let uuid = game.lan.as_ref().unwrap().hub.guests[0].uuid;
            let host = game.lan.as_mut().unwrap();
            let window = host
                .hub
                .open_menu_window(
                    12,
                    "minecraft:generic_9x3",
                    horizon_core::nbt::Tag::String("test".into()),
                    None,
                    Slots::Native,
                    vec![None; 27],
                    Some(Vec::new()),
                )
                .unwrap();
            host.hub.guests.update(0, |guest| {
                let menu = guest.menu.as_mut().unwrap();
                menu.registry_id = "test:panel".into();
                menu.mod_type = Some(panel);
                menu.asks_still_valid = asks_still_valid(menu.mod_type, &menu.registry_id);
            });
            let press = |game: &mut crate::game::Game<'_>, container, button| {
                game.lan_guest_packet(
                    12,
                    Serverbound::ContainerButtonClick(ContainerButtonClick { container, button }),
                );
            };
            // The open menu's press is heard, with the data write it makes answered.
            press(game, window, 5);
            assert_eq!(*HEARD.lock().unwrap(), [(uuid, window, 5)]);
            assert_eq!(*WROTE.lock().unwrap(), [true, false, false]);
            // A window the player does not have open is never heard.
            press(game, window + 1, 6);
            assert_eq!(HEARD.lock().unwrap().len(), 1);
            // A spectator's press is not heard either, as `handleContainerButtonClick`.
            game.lan
                .as_mut()
                .unwrap()
                .hub
                .guests
                .update(0, |guest| guest.game_mode = 3);
            press(game, window, 7);
            assert_eq!(HEARD.lock().unwrap().len(), 1);
        });
    });
}
