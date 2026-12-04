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

type Stack = Option<horizon_client::items::ItemStack>;

/// The guest's off hand and selected hotbar stack.
fn hands_of(game: &Game<'_>, conn: u32) -> (Stack, Stack) {
    let hub = &game.lan.as_ref().unwrap().hub;
    let g = hub.guests.iter().find(|g| g.conn == conn).unwrap();
    (g.offhand.clone(), g.inventory[g.selected].clone())
}

/// `player_sprint`: START and STOP_SPRINTING packets tell the mod which one, for which guest.
#[test]
#[ignore = "daily"]
fn a_mod_hears_a_guest_start_and_stop_sprinting() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_sprint(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerSprintEvent<'_>,
        ) {
            self.0.lock().unwrap().push(format!(
                "{} {} {}",
                event.player, event.name, event.sprinting
            ));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        for action in [1, 2, 0] {
            game.lan_guest_packet(
                12,
                S::PlayerCommand(play::PlayerCommand {
                    id: 31,
                    action,
                    data: 0,
                }),
            );
        }
        assert_eq!(
            *heard.lock().unwrap(),
            ["12 guest12 true", "12 guest12 false"]
        );
    });
}

/// `player_arm_swing` and `player_attack_cooldown_reset`: a punch resets the cooldown, then
/// swings the main hand, once each.
#[test]
#[ignore = "daily"]
fn a_punch_tells_the_mods_the_swing_and_the_cooldown_reset() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_arm_swing(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerArmSwingEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("swing {} {}", event.name, event.hand));
        }
        fn player_attack_cooldown_reset(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerAttackCooldownResetEvent<'_>,
        ) {
            self.0.lock().unwrap().push(format!("reset {}", event.name));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.lan_guest_packet(12, S::Punch(Default::default()));
        assert_eq!(
            *heard.lock().unwrap(),
            ["reset guest12", "swing guest12 mainhand"]
        );
    });
}

/// `player_swap_with_equipment_slot`: the swap-hands action swaps the guest's hands, then tells
/// the mod "offhand".
#[test]
#[ignore = "daily"]
fn swapping_hands_swaps_the_stacks_and_tells_the_mods() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_swap_with_equipment_slot(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerSwapWithEquipmentSlotEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {}", event.name, event.slot));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        let stone = horizon_client::items::ItemStack::new("minecraft:stone", 2);
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                let slot = g.selected;
                g.inventory[slot] = Some(stone.clone());
                g.offhand = None;
            })
            .unwrap();
        game.lan_guest_packet(
            12,
            S::PlayerAction(play::PlayerAction {
                action: 7,
                pos: [0; 3],
                direction: 0,
                sequence: 0,
            }),
        );
        let (offhand, main) = hands_of(game, 12);
        assert_eq!(offhand, Some(stone));
        assert_eq!(main, None);
        assert_eq!(*heard.lock().unwrap(), ["guest12 offhand"]);
    });
}
