#![cfg(test)]
//! Behaviour tests for the player, menu and command hooks of
//! `docs/design/mod-api/test-packages/players-and-menus.md`: a test mod listens, the engine
//! runs the real path (a guest's packet, a command, a tick), and the assertions are on what the
//! engine did with the answer.
use crate::game::{Game, native_guest_turn_tests::with_guests};
use horizon_protocol::packets::play::{self, Serverbound as S};
use mod_api::{Hooks, ModEntry, ServerHost};
use std::sync::{Arc, Mutex};

/// Runs `test` in a serving game with a LAN host and guests 12 and 13 (UUID = connection),
/// the mod `listener` installed.
fn with_listener(listener: impl Hooks + 'static, test: impl FnOnce(&mut Game<'_>)) {
    let mods: mod_api::Mods = vec![ModEntry::new("coverage", Box::new(listener))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_guests(test);
    });
}

fn open_chest_menu(game: &mut Game<'_>, uuid: u128, rows: u8) -> i32 {
    let host: &mut dyn ServerHost = game;
    host.open_menu(
        uuid,
        rows,
        mod_api::Text::literal("coverage"),
        Vec::new(),
        mod_api::MenuReplace::CloseFirst,
    )
    .unwrap()
    .unwrap()
}

fn guest_menu_window(game: &Game<'_>, conn: u32) -> Option<i32> {
    let host = game.lan.as_ref()?;
    host.hub
        .guests
        .iter()
        .find(|g| g.conn == conn)?
        .menu
        .as_ref()
        .map(|m| m.window)
}

type Heard = Arc<Mutex<Vec<String>>>;

/// `menu_closed`: a guest closing the menu a mod opened tells the mod, once, which window, and
/// the guest holds no menu afterwards; a second menu opened over the first tells the first's
/// close as well.
#[test]
#[ignore = "daily"]
fn a_mod_hears_the_close_of_the_menu_it_opened_for_a_guest() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn menu_closed(&self, _: &mut dyn ServerHost, event: &mut mod_api::MenuClosedEvent) {
            self.0
                .lock()
                .unwrap()
                .push(format!("closed {} {}", event.uuid, event.window));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        let first = open_chest_menu(game, 12, 1);
        assert_eq!(guest_menu_window(game, 12), Some(first));
        game.run_native_menu_events();
        assert!(heard.lock().unwrap().is_empty(), "opening is not a close");
        game.lan_guest_packet(
            12,
            S::ContainerClose(play::ContainerClose { container: first }),
        );
        game.run_native_menu_events();
        assert_eq!(guest_menu_window(game, 12), None);
        assert_eq!(*heard.lock().unwrap(), [format!("closed 12 {first}")]);
        // A menu opened over another closes the old one for the mods.
        let second = open_chest_menu(game, 12, 2);
        let third = open_chest_menu(game, 12, 3);
        game.run_native_menu_events();
        assert_ne!(second, third);
        assert_eq!(
            *heard.lock().unwrap(),
            [format!("closed 12 {first}"), format!("closed 12 {second}")]
        );
        // The other guest's menu is not told.
        game.lan_guest_packet(
            12,
            S::ContainerClose(play::ContainerClose { container: third }),
        );
        game.run_native_menu_events();
        assert_eq!(heard.lock().unwrap().len(), 3);
        assert_eq!(heard.lock().unwrap()[2], format!("closed 12 {third}"));
    });
}

/// `menu_clicked`: a guest's click in a mod's menu reaches the mod with the slot, button and mode
/// the packet carried, and moves nothing: the guest's inventory and cursor are as they were.
#[test]
#[ignore = "daily"]
fn a_click_in_a_mod_menu_reaches_the_mod_and_moves_nothing() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn menu_clicked(&self, _: &mut dyn ServerHost, event: &mut mod_api::MenuClickedEvent) {
            self.0.lock().unwrap().push(format!(
                "click {} {} slot {} button {} mode {}",
                event.uuid, event.window, event.slot, event.button, event.mode
            ));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        let stone = horizon_client::items::ItemStack::new("minecraft:stone", 5);
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| g.inventory[0] = Some(stone.clone()))
            .unwrap();
        let window = open_chest_menu(game, 12, 1);
        game.lan_guest_packet(
            12,
            S::ContainerClick(play::ContainerClick {
                container: window,
                state: 0,
                slot: 3,
                button: 1,
                input: 0,
                changed: Vec::new(),
                carried: None,
            }),
        );
        game.run_native_menu_events();
        assert_eq!(
            *heard.lock().unwrap(),
            [format!("click 12 {window} slot 3 button 1 mode 0")]
        );
        let hub = &game.lan.as_ref().unwrap().hub;
        let guest = hub.guests.iter().find(|g| g.conn == 12).unwrap();
        assert_eq!(guest.inventory[0], Some(stone));
        assert_eq!(guest.carried, None);
        // A click in the guest's own inventory (window 0) is vanilla's, not the mod's.
        game.lan_guest_packet(
            12,
            S::ContainerClick(play::ContainerClick {
                container: 0,
                state: 0,
                slot: 9,
                button: 0,
                input: 0,
                changed: Vec::new(),
                carried: None,
            }),
        );
        game.run_native_menu_events();
        assert_eq!(heard.lock().unwrap().len(), 1);
    });
}
