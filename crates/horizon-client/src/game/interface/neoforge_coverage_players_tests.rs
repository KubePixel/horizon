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

fn guest_slot(game: &Game<'_>, conn: u32, slot: usize) -> Stack {
    let hub = &game.lan.as_ref().unwrap().hub;
    hub.guests
        .iter()
        .find(|g| g.conn == conn)
        .unwrap()
        .menu_slot(slot)
}

fn wire_stack(
    game: &mut Game<'_>,
    item: &str,
    count: i32,
) -> Option<horizon_protocol::item::Stack> {
    let id = game.lan.as_mut().unwrap().hub.item_id(&Arc::from(item));
    Some(horizon_protocol::item::Stack::new(id, count))
}

/// `creative_slot`: a creative guest's slot write is heard before it happens; a mod's cancel keeps
/// the slot as it was, and without a cancel the slot takes the stack.
#[test]
#[ignore = "daily"]
fn a_part_cancels_a_creative_slot_write() {
    struct Listen(Heard, Arc<std::sync::atomic::AtomicBool>);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn creative_slot(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::CreativeSlotEvent<'_>,
        ) -> mod_api::Flow {
            self.0.lock().unwrap().push(format!(
                "{} {} {} {}",
                event.name, event.slot, event.item, event.count
            ));
            if self.1.load(std::sync::atomic::Ordering::Relaxed) {
                mod_api::Flow::Cancel
            } else {
                mod_api::Flow::Continue
            }
        }
    }
    let heard = Heard::default();
    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(true));
    with_listener(Listen(heard.clone(), cancel.clone()), |game| {
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| g.change_game_mode(1))
            .unwrap();
        let packet = |game: &mut Game<'_>, slot| {
            let item = wire_stack(game, "minecraft:stone", 3);
            game.lan_guest_packet(
                12,
                S::SetCreativeModeSlot(play::SetCreativeModeSlot { slot, item }),
            );
        };
        packet(game, 36);
        assert_eq!(
            guest_slot(game, 12, 36),
            None,
            "a cancelled write changes nothing"
        );
        cancel.store(false, std::sync::atomic::Ordering::Relaxed);
        packet(game, 37);
        assert_eq!(
            guest_slot(game, 12, 37),
            Some(horizon_client::items::ItemStack::new("minecraft:stone", 3))
        );
        assert_eq!(
            *heard.lock().unwrap(),
            [
                "guest12 36 minecraft:stone 3",
                "guest12 37 minecraft:stone 3"
            ]
        );
    });
}

/// `player_bundle_item_select`: a guest's selection in a bundle in their hotbar selects the item
/// (`bundle_selected`), and the mod hears the slot and index.
#[test]
#[ignore = "daily"]
fn a_bundle_selection_selects_the_item_and_tells_the_mods() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_bundle_item_select(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerBundleItemSelectEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {} {}", event.name, event.slot, event.index));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        let mut bundle = horizon_client::items::ItemStack::new("minecraft:bundle", 1);
        bundle
            .extra
            .get_or_insert_with(Default::default)
            .bundle_contents = vec![
            horizon_client::items::ItemStack::new("minecraft:stone", 2),
            horizon_client::items::ItemStack::new("minecraft:dirt", 2),
        ];
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| g.inventory[0] = Some(bundle.clone()))
            .unwrap();
        game.lan_guest_packet(
            12,
            S::SelectBundleItem(play::SelectBundleItem { slot: 36, index: 1 }),
        );
        let hub = &game.lan.as_ref().unwrap().hub;
        let g = hub.guests.iter().find(|g| g.conn == 12).unwrap();
        assert_eq!(
            g.inventory[0]
                .as_ref()
                .unwrap()
                .extra
                .as_ref()
                .unwrap()
                .bundle_selected
                .0,
            1
        );
        assert_eq!(*heard.lock().unwrap(), ["guest12 36 1"]);
    });
}

/// `player_pong`: the game tells the mods which guest answered which ping.
#[test]
#[ignore = "daily"]
fn a_mod_hears_which_guest_answered_which_ping() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_pong(&self, _: &mut dyn ServerHost, event: &mut mod_api::PlayerPongEvent<'_>) {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {} {}", event.player, event.name, event.id));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.announce_player_pong(13, 7);
        game.announce_player_pong(99, 8);
        assert_eq!(
            *heard.lock().unwrap(),
            ["13 guest13 7"],
            "a connection with no guest is not told"
        );
    });
}

/// `player_edit_book`: a guest's edit of the book and quill in their hand is heard first; a mod's
/// cancel leaves the book as it was, and without one the pages are written.
#[test]
#[ignore = "daily"]
fn a_part_cancels_a_book_edit() {
    struct Listen(Heard, Arc<std::sync::atomic::AtomicBool>);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_edit_book(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerEditBookEvent<'_>,
        ) -> mod_api::Flow {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {} {}", event.name, event.pages, event.signing));
            if self.1.load(std::sync::atomic::Ordering::Relaxed) {
                mod_api::Flow::Cancel
            } else {
                mod_api::Flow::Continue
            }
        }
    }
    let heard = Heard::default();
    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(true));
    with_listener(Listen(heard.clone(), cancel.clone()), |game| {
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                g.inventory[0] = Some(horizon_client::items::ItemStack::new(
                    "minecraft:writable_book",
                    1,
                ));
            })
            .unwrap();
        let edit = |game: &mut Game<'_>| {
            game.lan_guest_packet(
                12,
                S::EditBook(play::EditBook {
                    slot: 0,
                    pages: vec!["hello".into()],
                    title: None,
                }),
            );
        };
        let pages = |game: &Game<'_>| {
            let hub = &game.lan.as_ref().unwrap().hub;
            let g = hub.guests.iter().find(|g| g.conn == 12).unwrap();
            g.inventory[0]
                .as_ref()
                .unwrap()
                .extra
                .as_ref()
                .map(|e| e.writable_pages.clone())
                .unwrap_or_default()
        };
        edit(game);
        assert!(pages(game).is_empty(), "a cancelled edit writes nothing");
        cancel.store(false, std::sync::atomic::Ordering::Relaxed);
        edit(game);
        assert_eq!(pages(game), ["hello"]);
        assert_eq!(
            *heard.lock().unwrap(),
            ["guest12 1 false", "guest12 1 false"]
        );
    });
}

/// `player_launch_projectile` and `player_egg_throw`: a guest throwing an egg launches one
/// projectile, uses up one egg, and the mods hear the launch and the egg throw; a snowball is
/// a launch but no egg throw.
#[test]
#[ignore = "daily"]
fn throwing_an_egg_launches_a_projectile_and_tells_the_mods() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_launch_projectile(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerLaunchProjectileEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("launch {}", event.item));
        }
        fn player_egg_throw(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerEggThrowEvent<'_>,
        ) {
            self.0.lock().unwrap().push(format!("egg {}", event.name));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        for item in ["minecraft:egg", "minecraft:snowball"] {
            game.lan
                .as_mut()
                .unwrap()
                .hub
                .update_guest(12, |g| {
                    g.inventory[0] = Some(horizon_client::items::ItemStack::new(item, 4))
                })
                .unwrap();
            let before = game.creatures.projectiles.len();
            game.lan_guest_packet(
                12,
                S::UseItem(play::UseItem {
                    hand: 0,
                    sequence: 1,
                    yaw: 0.0,
                    pitch: 0.0,
                }),
            );
            assert_eq!(game.creatures.projectiles.len(), before + 1, "{item}");
            let hub = &game.lan.as_ref().unwrap().hub;
            let g = hub.guests.iter().find(|g| g.conn == 12).unwrap();
            assert_eq!(g.inventory[0].as_ref().unwrap().count, 3, "{item}");
        }
        assert_eq!(
            *heard.lock().unwrap(),
            [
                "egg guest12",
                "launch minecraft:egg",
                "launch minecraft:snowball"
            ]
        );
    });
}

fn interact(game: &mut Game<'_>, id: i32) {
    game.lan_guest_packet(
        12,
        S::Interact(play::Interact {
            id,
            hand: 0,
            location: [0.0; 3],
            secondary: false,
        }),
    );
}

/// `player_item_frame_change`: a guest putting an item in a frame fills it and uses up the item;
/// a second use rotates it; the mod hears each, with the frame's state after.
#[test]
#[ignore = "daily"]
fn an_item_frame_use_changes_the_frame_and_tells_the_mods() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_item_frame_change(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerItemFrameChangeEvent<'_>,
        ) {
            self.0.lock().unwrap().push(format!(
                "{} {} {}",
                event.action, event.item, event.rotation
            ));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.item_frames.push(horizon_client::entities::ItemFrame {
            attachment_lifetime: Default::default(),
            join: Default::default(),
            id: 951,
            pos: [3, 64, 6],
            facing: 3,
            glow: false,
            item: None,
            rotation: 0,
            drop_chance: 1.0,
            fixed: false,
            invisible: false,
            check_interval: 0,
            custom_name: None,
            random: horizon_core::random::EntityRandom::own(
                horizon_core::random::LegacyRandom::new(1),
            ),
        });
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                g.inventory[0] = Some(horizon_client::items::ItemStack::new("minecraft:stone", 2))
            })
            .unwrap();
        interact(game, 951);
        assert_eq!(
            game.item_frames[0]
                .item
                .as_ref()
                .map(|s| s.item.to_string()),
            Some("minecraft:stone".into())
        );
        assert_eq!(hands_of(game, 12).1.map(|s| s.count), Some(1));
        interact(game, 951);
        assert_eq!(game.item_frames[0].rotation, 1);
        assert_eq!(
            *heard.lock().unwrap(),
            ["put minecraft:stone 0", "rotate minecraft:stone 1"]
        );
    });
}

/// `player_xp_level_change` and `player_level_change`: `/experience add` of levels to a guest is
/// asked first (the mod may change or cancel the levels), and the applied change is told after.
#[test]
#[ignore = "daily"]
fn a_part_changes_and_cancels_the_levels_a_command_gives() {
    use std::sync::atomic::{AtomicI32, Ordering};
    /// 0 keeps the levels, 1 cancels, otherwise the levels become this answer.
    struct Listen(Heard, Arc<AtomicI32>);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_xp_level_change(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerXpLevelChangeEvent<'_>,
        ) -> mod_api::Flow {
            self.0
                .lock()
                .unwrap()
                .push(format!("asked {} {}", event.name, event.levels));
            match self.1.load(Ordering::Relaxed) {
                0 => mod_api::Flow::Continue,
                1 => mod_api::Flow::Cancel,
                n => {
                    event.levels = n;
                    mod_api::Flow::Continue
                }
            }
        }
        fn player_level_change(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerLevelChangeEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("changed {} {}", event.from, event.to));
        }
    }
    let heard = Heard::default();
    let answer = Arc::new(AtomicI32::new(1));
    with_listener(Listen(heard.clone(), answer.clone()), |game| {
        game.set_allow_commands(true);
        let level = |game: &Game<'_>| {
            let hub = &game.lan.as_ref().unwrap().hub;
            hub.guests.iter().find(|g| g.conn == 12).unwrap().xp_level
        };
        assert!(game.run_command("experience add guest12 5 levels"));
        assert_eq!(level(game), 0, "a cancelled change leaves the level");
        answer.store(10, Ordering::Relaxed);
        assert!(game.run_command("experience add guest12 5 levels"));
        assert_eq!(level(game), 10, "the mod's levels are the ones given");
        answer.store(0, Ordering::Relaxed);
        assert!(game.run_command("experience add guest12 2 levels"));
        assert_eq!(level(game), 12);
        assert_eq!(
            *heard.lock().unwrap(),
            [
                "asked guest12 5",
                "asked guest12 5",
                "changed 0 10",
                "asked guest12 2",
                "changed 10 12"
            ]
        );
    });
}

fn guest_position(game: &Game<'_>, conn: u32) -> [f64; 3] {
    let hub = &game.lan.as_ref().unwrap().hub;
    hub.guests.iter().find(|g| g.conn == conn).unwrap().position
}

/// `player_teleported`: `/tp` of a guest moves them and tells the mods where from and to.
#[test]
#[ignore = "daily"]
fn a_command_teleport_moves_the_guest_and_tells_the_mods() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_teleported(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerTeleportedEvent<'_>,
        ) {
            self.0.lock().unwrap().push(format!(
                "{} {:?} {:?} {}",
                event.name, event.from, event.to, event.dimension
            ));
        }
        fn player_teleport_cause(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerTeleportCauseEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("cause {} {}", event.name, event.cause));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.set_allow_commands(true);
        assert!(game.run_command("tp guest12 10 70 12"));
        assert_eq!(guest_position(game, 12), [10.5, 70.0, 12.5]);
        let heard = heard.lock().unwrap();
        assert!(heard.contains(
            &"guest12 [3.0, 64.0, 5.0] [10.5, 70.0, 12.5] minecraft:overworld".to_owned()
        ));
        assert!(heard.contains(&"cause guest12 command".to_owned()));
    });
}

/// `player_xp_change`: `/experience add ... points` is asked first; the mod may change the points
/// or cancel.
#[test]
#[ignore = "daily"]
fn a_part_changes_and_cancels_the_points_a_command_gives() {
    use std::sync::atomic::{AtomicI32, Ordering};
    /// 0 keeps the points, 1 cancels, otherwise the points become this answer.
    struct Listen(Heard, Arc<AtomicI32>);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_xp_change(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerXpChangeEvent<'_>,
        ) -> mod_api::Flow {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {}", event.name, event.amount));
            match self.1.load(Ordering::Relaxed) {
                0 => mod_api::Flow::Continue,
                1 => mod_api::Flow::Cancel,
                n => {
                    event.amount = n;
                    mod_api::Flow::Continue
                }
            }
        }
    }
    let heard = Heard::default();
    let answer = Arc::new(AtomicI32::new(1));
    with_listener(Listen(heard.clone(), answer.clone()), |game| {
        game.set_allow_commands(true);
        let total = |game: &Game<'_>| {
            let hub = &game.lan.as_ref().unwrap().hub;
            hub.guests.iter().find(|g| g.conn == 12).unwrap().xp_total
        };
        assert!(game.run_command("experience add guest12 5 points"));
        assert_eq!(total(game), 0, "a cancelled change gives nothing");
        answer.store(9, Ordering::Relaxed);
        assert!(game.run_command("experience add guest12 5 points"));
        assert_eq!(total(game), 9);
        answer.store(0, Ordering::Relaxed);
        assert!(game.run_command("experience add guest12 2 points"));
        assert_eq!(total(game), 11);
        assert_eq!(heard.lock().unwrap().len(), 3);
    });
}

/// `player_recipe_discovered`: `/recipe give` is asked per recipe; a mod's cancel keeps the recipe
/// locked.
#[test]
#[ignore = "daily"]
fn a_part_cancels_a_recipe_unlock() {
    struct Listen(Heard, Arc<std::sync::atomic::AtomicBool>);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_recipe_discovered(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerRecipeDiscoveredEvent<'_>,
        ) -> mod_api::Flow {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {}", event.name, event.recipe));
            if self.1.load(std::sync::atomic::Ordering::Relaxed) {
                mod_api::Flow::Cancel
            } else {
                mod_api::Flow::Continue
            }
        }
    }
    let heard = Heard::default();
    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(true));
    with_listener(Listen(heard.clone(), cancel.clone()), |game| {
        game.set_allow_commands(true);
        let knows = |game: &Game<'_>| {
            let hub = &game.lan.as_ref().unwrap().hub;
            hub.guests
                .iter()
                .find(|g| g.conn == 12)
                .unwrap()
                .recipe_book
                .knows("minecraft:stick")
        };
        game.run_command("recipe give guest12 minecraft:stick");
        assert!(!knows(game), "a cancelled unlock keeps the recipe locked");
        cancel.store(false, std::sync::atomic::Ordering::Relaxed);
        game.run_command("recipe give guest12 minecraft:stick");
        assert!(knows(game));
        assert_eq!(heard.lock().unwrap()[0], "guest12 minecraft:stick");
    });
}

/// `player_flower_pot_manipulate`: a guest using a poppy on an empty pot pots it, uses up the
/// flower, and the mods hear where and what.
#[test]
#[ignore = "daily"]
fn potting_a_flower_changes_the_block_and_tells_the_mods() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_flower_pot_manipulate(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerFlowerPotManipulateEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {:?} {}", event.name, event.pos, event.plant));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let registry = game.pack.assets.registry;
        let pot = registry.default_state("minecraft:flower_pot").unwrap();
        let potted = registry.default_state("minecraft:potted_poppy").unwrap();
        game.world.set(3, 63, 6, pot).unwrap();
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                g.inventory[0] = Some(horizon_client::items::ItemStack::new("minecraft:poppy", 2))
            })
            .unwrap();
        game.lan_guest_packet(
            12,
            S::UseItemOn(play::UseItemOn {
                hand: 0,
                pos: [3, 63, 6],
                face: 1,
                cursor: [0.5, 0.5, 0.5],
                inside: false,
                world_border: false,
                sequence: 1,
            }),
        );
        assert_eq!(game.world.block(3, 63, 6), potted);
        assert_eq!(hands_of(game, 12).1.map(|s| s.count), Some(1));
        assert_eq!(
            *heard.lock().unwrap(),
            ["guest12 [3, 63, 6] minecraft:poppy"]
        );
    });
}

/// `player_insert_lectern_book`: a guest using a book on a lectern puts it there (the block shows
/// a book, the hand is empty) and the mods hear where and which book.
#[test]
#[ignore = "daily"]
fn a_book_used_on_a_lectern_is_placed_and_tells_the_mods() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_insert_lectern_book(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerInsertLecternBookEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {:?}", event.name, event.pos));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let registry = game.pack.assets.registry;
        let lectern = registry.default_state("minecraft:lectern").unwrap();
        game.world.set(3, 63, 6, lectern).unwrap();
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                g.inventory[0] = Some(horizon_client::items::ItemStack::new(
                    "minecraft:writable_book",
                    1,
                ))
            })
            .unwrap();
        game.lan_guest_packet(
            12,
            S::UseItemOn(play::UseItemOn {
                hand: 0,
                pos: [3, 63, 6],
                face: 1,
                cursor: [0.5, 0.5, 0.5],
                inside: false,
                world_border: false,
                sequence: 1,
            }),
        );
        let with_book = registry
            .resolve(&horizon_world::chunk::BlockState {
                name: "minecraft:lectern".into(),
                properties: [
                    ("facing".to_string(), "north".to_string()),
                    ("has_book".to_string(), "true".to_string()),
                    ("powered".to_string(), "false".to_string()),
                ]
                .into(),
            })
            .unwrap();
        assert_eq!(game.world.block(3, 63, 6), with_book);
        assert_eq!(hands_of(game, 12).1, None);
        assert_eq!(*heard.lock().unwrap(), ["guest12 [3, 63, 6]"]);
    });
}

/// `player_name_entity`: a guest using a named name tag on a sheep names it, uses up the tag, and
/// the mods hear which entity and what name.
#[test]
#[ignore = "daily"]
fn a_name_tag_names_the_mob_and_tells_the_mods() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_name_entity(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerNameEntityEvent<'_>,
        ) {
            self.0.lock().unwrap().push(format!(
                "{} {} {}",
                event.name, event.entity_id, event.entity_name
            ));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.mobs.push(horizon_client::mobs::Mob::new(
            77,
            game.res.mob_types().get("minecraft:sheep").unwrap().clone(),
            horizon_core::geometry::Vec3::new(3.0, 64.0, 6.5),
            0.0,
        ));
        let mut tag = horizon_client::items::ItemStack::new("minecraft:name_tag", 1);
        tag.data_mut().custom_name = Some(horizon_core::nbt::Tag::String("Dolly".into()));
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| g.inventory[0] = Some(tag.clone()))
            .unwrap();
        interact(game, 77);
        assert_eq!(game.mobs[0].custom_name.as_deref(), Some("Dolly"));
        assert!(game.mobs[0].persistent);
        assert_eq!(hands_of(game, 12).1, None);
        assert_eq!(*heard.lock().unwrap(), ["guest12 77 Dolly"]);
    });
}

/// `player_toggle_entity_age_lock`: a golden dandelion on a baby sheep freezes its growth, a
/// second one lets it grow again; the mods hear the new state each time.
#[test]
#[ignore = "daily"]
fn a_golden_dandelion_toggles_a_babys_age_lock_and_tells_the_mods() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_toggle_entity_age_lock(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerToggleEntityAgeLockEvent<'_>,
        ) {
            self.0.lock().unwrap().push(format!(
                "{} {} {}",
                event.name, event.entity_id, event.locked
            ));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        let mut lamb = horizon_client::mobs::Mob::new(
            77,
            game.res.mob_types().get("minecraft:sheep").unwrap().clone(),
            horizon_core::geometry::Vec3::new(3.0, 64.0, 6.5),
            0.0,
        );
        lamb.extra.age = -24000;
        game.mobs.push(lamb);
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                g.inventory[0] = Some(horizon_client::items::ItemStack::new(
                    "minecraft:golden_dandelion",
                    4,
                ));
            })
            .unwrap();
        interact(game, 77);
        assert!(game.mobs[0].extra.age_locked);
        // The lock's particle timer refuses another use at once.
        interact(game, 77);
        assert!(game.mobs[0].extra.age_locked);
        game.mobs[0].extra.age_lock_particle_timer = 0;
        interact(game, 77);
        assert!(!game.mobs[0].extra.age_locked);
        assert_eq!(
            *heard.lock().unwrap(),
            ["guest12 77 true", "guest12 77 false"]
        );
    });
}

/// `player_ready_arrow` and `player_stop_using_item`: releasing a drawn bow tells the mods the
/// arrow and the stop, once; a second release has nothing in use and tells them nothing.
#[test]
#[ignore = "daily"]
fn releasing_a_drawn_bow_tells_the_mods_once() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_ready_arrow(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerReadyArrowEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("ready {} {}", event.name, event.arrow));
        }
        fn player_stop_using_item(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerStopUsingItemEvent<'_>,
        ) {
            self.0.lock().unwrap().push(format!("stop {}", event.name));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                g.inventory[0] = Some(horizon_client::items::ItemStack::new("minecraft:bow", 1));
                g.inventory[9] = Some(horizon_client::items::ItemStack::new("minecraft:arrow", 8));
            })
            .unwrap();
        game.lan_guest_packet(
            12,
            S::UseItem(play::UseItem {
                hand: 0,
                sequence: 1,
                yaw: 0.0,
                pitch: 0.0,
            }),
        );
        let release = |game: &mut Game<'_>| {
            game.lan_guest_packet(
                12,
                S::PlayerAction(play::PlayerAction {
                    action: 6,
                    pos: [0; 3],
                    direction: 0,
                    sequence: 0,
                }),
            );
        };
        release(game);
        release(game);
        assert_eq!(
            *heard.lock().unwrap(),
            ["ready guest12 minecraft:arrow", "stop guest12"]
        );
    });
}

/// `player_lectern_page_change` and `player_take_lectern_book`: a guest turning the page of a
/// lectern's book and then taking it; the mods hear the page and the book, and the lectern is
/// empty afterwards with the book in the guest's inventory.
#[test]
#[ignore = "daily"]
fn turning_a_lectern_page_and_taking_its_book_tells_the_mods() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_lectern_page_change(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerLecternPageChangeEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("page {:?} {}", event.pos, event.page));
        }
        fn player_take_lectern_book(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerTakeLecternBookEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("take {:?} {}", event.pos, event.book));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let registry = game.pack.assets.registry;
        let lectern = registry.default_state("minecraft:lectern").unwrap();
        game.world.set(3, 63, 6, lectern).unwrap();
        let mut book = horizon_client::items::ItemStack::new("minecraft:writable_book", 1);
        book.data_mut().writable_pages = vec!["a".into(), "b".into(), "c".into()];
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| g.inventory[0] = Some(book.clone()))
            .unwrap();
        let use_lectern = |game: &mut Game<'_>| {
            game.lan_guest_packet(
                12,
                S::UseItemOn(play::UseItemOn {
                    hand: 0,
                    pos: [3, 63, 6],
                    face: 1,
                    cursor: [0.5, 0.5, 0.5],
                    inside: false,
                    world_border: false,
                    sequence: 1,
                }),
            );
        };
        use_lectern(game);
        use_lectern(game);
        let window = crate::game::native_menus::open_menu_of(game.lan.as_ref().unwrap(), 12)
            .expect("the lectern's menu opened")
            .0;
        let button = |game: &mut Game<'_>, button| {
            game.lan_guest_packet(
                12,
                S::ContainerButtonClick(play::ContainerButtonClick {
                    container: window,
                    button,
                }),
            );
        };
        button(game, 2);
        button(game, 3);
        assert_eq!(
            game.world.block(3, 63, 6),
            lectern,
            "the book left the lectern"
        );
        let hub = &game.lan.as_ref().unwrap().hub;
        let g = hub.guests.iter().find(|g| g.conn == 12).unwrap();
        assert!(
            g.inventory
                .iter()
                .flatten()
                .any(|s| &*s.item == "minecraft:writable_book")
        );
        assert_eq!(
            *heard.lock().unwrap(),
            [
                "page [3, 63, 6] 1",
                "take [3, 63, 6] minecraft:writable_book"
            ]
        );
    });
}

/// `player_map_filled`: a guest using an empty map gets a filled one in hand, and the mods hear
/// the new map's id.
#[test]
#[ignore = "daily"]
fn using_an_empty_map_fills_it_and_tells_the_mods() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_map_filled(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerMapFilledEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {}", event.name, event.map_id));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                g.inventory[0] = Some(horizon_client::items::ItemStack::new("minecraft:map", 1));
            })
            .unwrap();
        game.lan_guest_packet(
            12,
            S::UseItem(play::UseItem {
                hand: 0,
                sequence: 1,
                yaw: 0.0,
                pitch: 0.0,
            }),
        );
        let held = hands_of(game, 12).1.expect("the filled map is in hand");
        assert_eq!(&*held.item, "minecraft:filled_map");
        let id = held.extra.as_ref().unwrap().map_id.unwrap();
        assert_eq!(*heard.lock().unwrap(), [format!("guest12 {id}")]);
    });
}

/// `explosion_prime`: a server explosion is announced with its centre and radius, and then
/// still destroys the blocks around it.
#[test]
#[ignore = "daily"]
fn an_explosion_is_announced_and_still_happens() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn explosion_prime(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::ExplosionPrimeEvent,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("{:?} {}", event.center, event.radius));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let registry = game.pack.assets.registry;
        let dirt = registry.default_state("minecraft:dirt").unwrap();
        game.options.dedicated = Some(Vec::new());
        game.world.set(2, 65, 3, dirt).unwrap();
        game.server_explode(
            [1.5, 65.5, 3.5],
            4.0,
            crate::game::explosion::BlockInteraction::Destroy,
            false,
        )
        .unwrap();
        assert_eq!(game.world.block(2, 65, 3), game.world.air);
        assert_eq!(*heard.lock().unwrap(), ["[1.5, 65.5, 3.5] 4"]);
    });
}

/// `player_fish`: a guest's cast is asked first; a cancelled cast puts no line in the water, so
/// the next use is a cast again, while an allowed one makes the next use a reel-in.
#[test]
#[ignore = "daily"]
fn a_part_cancels_a_fishing_cast() {
    struct Listen(Heard, Arc<std::sync::atomic::AtomicBool>);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_fish(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerFishEvent<'_>,
        ) -> mod_api::Flow {
            self.0.lock().unwrap().push(format!("{}", event.state));
            if self.1.load(std::sync::atomic::Ordering::Relaxed) {
                mod_api::Flow::Cancel
            } else {
                mod_api::Flow::Continue
            }
        }
    }
    let heard = Heard::default();
    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(true));
    with_listener(Listen(heard.clone(), cancel.clone()), |game| {
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                g.inventory[0] = Some(horizon_client::items::ItemStack::new(
                    "minecraft:fishing_rod",
                    1,
                ));
            })
            .unwrap();
        let use_rod = |game: &mut Game<'_>| {
            game.lan_guest_packet(
                12,
                S::UseItem(play::UseItem {
                    hand: 0,
                    sequence: 1,
                    yaw: 0.0,
                    pitch: 0.0,
                }),
            );
        };
        use_rod(game);
        use_rod(game);
        cancel.store(false, std::sync::atomic::Ordering::Relaxed);
        use_rod(game);
        use_rod(game);
        let heard = heard.lock().unwrap();
        assert_eq!(
            heard[..3],
            ["0", "0", "0"],
            "no line stays in the water while casts are cancelled"
        );
        assert_ne!(heard[3], "0", "an allowed cast leaves a line to reel in");
    });
}

/// `can_player_sleep`, `player_bed_enter` and `player_deep_sleep`: a mod's problem refuses the
/// bed, a cancelled bed entry keeps the guest standing, and an allowed one puts them to sleep, and
/// after 100 ticks the mods hear the deep sleep once.
#[test]
#[ignore = "daily"]
fn a_part_refuses_a_bed_and_hears_the_deep_sleep() {
    use std::sync::atomic::{AtomicI32, Ordering};
    /// 1 refuses with a problem, 2 cancels the bed entry, 0 leaves both alone.
    struct Listen(Heard, Arc<AtomicI32>);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn can_player_sleep(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::CanPlayerSleepEvent<'_>,
        ) {
            self.0.lock().unwrap().push(format!("can {:?}", event.pos));
            if self.1.load(Ordering::Relaxed) == 1 {
                *event.problem = Some("other_problem".into());
            }
        }
        fn player_bed_enter(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerBedEnterEvent<'_>,
        ) -> mod_api::Flow {
            self.0
                .lock()
                .unwrap()
                .push(format!("enter {:?}", event.pos));
            if self.1.load(Ordering::Relaxed) == 2 {
                mod_api::Flow::Cancel
            } else {
                mod_api::Flow::Continue
            }
        }
        fn player_deep_sleep(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerDeepSleepEvent<'_>,
        ) {
            self.0.lock().unwrap().push(format!("deep {}", event.name));
        }
    }
    let heard = Heard::default();
    let mode = Arc::new(AtomicI32::new(1));
    with_listener(Listen(heard.clone(), mode.clone()), |game| {
        game.set_allow_commands(true);
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        game.world.day_time = 18_000;
        let registry = game.pack.assets.registry;
        for (z, part) in [(8, "foot"), (7, "head")] {
            let state = registry
                .resolve(&horizon_world::chunk::BlockState {
                    name: "minecraft:red_bed".into(),
                    properties: [
                        ("facing".to_string(), "north".to_string()),
                        ("occupied".to_string(), "false".to_string()),
                        ("part".to_string(), part.to_string()),
                    ]
                    .into(),
                })
                .unwrap();
            game.world.set(3, 63, z, state).unwrap();
        }
        let sleeping = |game: &Game<'_>| {
            let hub = &game.lan.as_ref().unwrap().hub;
            hub.guests.iter().find(|g| g.conn == 12).unwrap().sleeping
        };
        let use_bed = |game: &mut Game<'_>| {
            game.lan_guest_packet(
                12,
                S::UseItemOn(play::UseItemOn {
                    hand: 0,
                    pos: [3, 63, 7],
                    face: 1,
                    cursor: [0.5, 0.5, 0.5],
                    inside: false,
                    world_border: false,
                    sequence: 1,
                }),
            );
        };
        use_bed(game);
        assert!(!sleeping(game), "a mod's problem refuses the bed");
        mode.store(2, Ordering::Relaxed);
        use_bed(game);
        assert!(
            !sleeping(game),
            "a cancelled bed entry keeps the guest standing"
        );
        mode.store(0, Ordering::Relaxed);
        use_bed(game);
        assert!(sleeping(game));
        for _ in 0..105 {
            game.tick().unwrap();
        }
        let heard = heard.lock().unwrap();
        assert_eq!(
            heard.iter().filter(|line| line.starts_with("can ")).count(),
            3
        );
        assert_eq!(
            heard
                .iter()
                .filter(|line| line.starts_with("enter "))
                .count(),
            2
        );
        assert_eq!(
            heard.iter().filter(|line| *line == "deep guest12").count(),
            1
        );
    });
}

/// `player_advancement_done`: granting a guest an advancement tells the mods once; granting it
/// again, already done, tells them nothing.
#[test]
#[ignore = "daily"]
fn a_mod_hears_an_advancement_completed_once() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_advancement_done(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerAdvancementDoneEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {}", event.name, event.advancement));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.set_allow_commands(true);
        game.run_command("reload");
        assert!(game.adv.tree.find_id("minecraft:story/root").is_some());
        game.run_command("advancement grant guest12 only minecraft:story/root");
        game.run_command("advancement grant guest12 only minecraft:story/root");
        assert_eq!(*heard.lock().unwrap(), ["guest12 minecraft:story/root"]);
    });
}

/// `player_stonecutter_recipe_select`: a guest picking a recipe at a stonecutter with stone in it
/// gets that recipe's result in the output slot, and the mods hear the button.
#[test]
#[ignore = "daily"]
fn a_stonecutter_selection_shows_the_result_and_tells_the_mods() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_stonecutter_recipe_select(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerStonecutterRecipeSelectEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {}", event.name, event.recipe));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let cutter = game
            .pack
            .assets
            .registry
            .default_state("minecraft:stonecutter")
            .unwrap();
        game.world.set(3, 63, 6, cutter).unwrap();
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                g.inventory[0] = Some(horizon_client::items::ItemStack::new("minecraft:stone", 8));
            })
            .unwrap();
        // The stone goes into the empty hand's first slot through the inventory, so the hand is
        // empty for the use that opens the station.
        game.lan_guest_packet(
            12,
            S::UseItemOn(play::UseItemOn {
                hand: 0,
                pos: [3, 63, 6],
                face: 1,
                cursor: [0.5, 0.5, 0.5],
                inside: false,
                world_border: false,
                sequence: 1,
            }),
        );
        let window = game.lan.as_ref().unwrap().menus[&12]
            .station
            .as_ref()
            .expect("the stonecutter opened")
            .window;
        let click = |game: &mut Game<'_>, slot: i16| {
            game.lan_guest_packet(
                12,
                S::ContainerClick(play::ContainerClick {
                    container: window,
                    state: 0,
                    slot,
                    button: 0,
                    input: 0,
                    changed: Vec::new(),
                    carried: None,
                }),
            );
        };
        // Hotbar slot 0 is menu slot 29; pick the stack up and put it in the input slot.
        click(game, 29);
        click(game, 0);
        game.lan_guest_packet(
            12,
            S::ContainerButtonClick(play::ContainerButtonClick {
                container: window,
                button: 0,
            }),
        );
        let station = game.lan.as_ref().unwrap().menus[&12]
            .station
            .as_ref()
            .unwrap();
        assert!(
            station.menu.slot(1).is_some(),
            "the selected recipe's result is in the output"
        );
        assert_eq!(heard.lock().unwrap().len(), 1);
    });
}

/// `player_jump`: a guest's accepted jump from the ground gives them upward velocity, and the
/// mods hear it once.
#[test]
#[ignore = "daily"]
fn a_guests_jump_launches_them_and_tells_the_mods() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_jump(&self, _: &mut dyn ServerHost, event: &mut mod_api::PlayerJumpEvent<'_>) {
            self.0.lock().unwrap().push(event.name.to_owned());
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        game.guest_jump(12, [3.0, 64.0, 5.0], 0.0);
        let hub = &game.lan.as_ref().unwrap().hub;
        let g = hub.guests.iter().find(|g| g.conn == 12).unwrap();
        let motion = g.motion.as_ref().expect("the guest has a body");
        assert!(
            motion.velocity.y > 0.3,
            "a jump launches upward: {}",
            motion.velocity.y
        );
        assert_eq!(*heard.lock().unwrap(), ["guest12"]);
    });
}

/// `player_died`: killing a guest tells the mods once, with the death cause when the game knows
/// it, and the guest is dead.
#[test]
#[ignore = "daily"]
fn killing_a_guest_tells_the_mods_once() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_died(&self, _: &mut dyn ServerHost, event: &mut mod_api::PlayerDiedEvent<'_>) {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {:?}", event.player, event.cause));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.set_allow_commands(true);
        assert!(game.run_command("kill guest12"));
        for _ in 0..5 {
            game.tick().unwrap();
        }
        let hub = &game.lan.as_ref().unwrap().hub;
        assert!(hub.guests.iter().find(|g| g.conn == 12).unwrap().dead);
        assert_eq!(heard.lock().unwrap().len(), 1);
        assert!(heard.lock().unwrap()[0].starts_with("12 "));
    });
}

/// `player_shear_entity`: a guest shearing a sheep is asked first; a mod's cancel keeps the wool.
#[test]
#[ignore = "daily"]
fn a_part_cancels_shearing_a_sheep() {
    struct Listen(Heard, Arc<std::sync::atomic::AtomicBool>);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_shear_entity(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerShearEntityEvent<'_>,
        ) -> mod_api::Flow {
            self.0.lock().unwrap().push(format!(
                "{} {} {}",
                event.name, event.entity_id, event.off_hand
            ));
            if self.1.load(std::sync::atomic::Ordering::Relaxed) {
                mod_api::Flow::Cancel
            } else {
                mod_api::Flow::Continue
            }
        }
    }
    let heard = Heard::default();
    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(true));
    with_listener(Listen(heard.clone(), cancel.clone()), |game| {
        game.mobs.push(horizon_client::mobs::Mob::new(
            77,
            game.res.mob_types().get("minecraft:sheep").unwrap().clone(),
            horizon_core::geometry::Vec3::new(3.0, 64.0, 6.5),
            0.0,
        ));
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                g.inventory[0] = Some(horizon_client::items::ItemStack::new("minecraft:shears", 1))
            })
            .unwrap();
        interact(game, 77);
        assert!(
            !game.mobs[0].extra.sheared,
            "a cancelled shear keeps the wool"
        );
        cancel.store(false, std::sync::atomic::Ordering::Relaxed);
        interact(game, 77);
        assert!(game.mobs[0].extra.sheared);
        assert_eq!(
            *heard.lock().unwrap(),
            ["guest12 77 false", "guest12 77 false"]
        );
    });
}

/// `player_pick_item`: a creative guest's pick of a block gives its item; a mod's cancel gives
/// nothing.
#[test]
#[ignore = "daily"]
fn a_part_cancels_a_creative_block_pick() {
    struct Listen(Heard, Arc<std::sync::atomic::AtomicBool>);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_pick_item(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerPickItemEvent<'_>,
        ) -> mod_api::Flow {
            self.0.lock().unwrap().push(format!(
                "{} {} {:?}",
                event.name, event.from_entity, event.pos
            ));
            if self.1.load(std::sync::atomic::Ordering::Relaxed) {
                mod_api::Flow::Cancel
            } else {
                mod_api::Flow::Continue
            }
        }
    }
    let heard = Heard::default();
    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(true));
    with_listener(Listen(heard.clone(), cancel.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let stone = game
            .pack
            .assets
            .registry
            .default_state("minecraft:stone")
            .unwrap();
        game.world.set(3, 63, 5, stone).unwrap();
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| g.change_game_mode(1))
            .unwrap();
        let has_stone = |game: &Game<'_>| {
            let hub = &game.lan.as_ref().unwrap().hub;
            let g = hub.guests.iter().find(|g| g.conn == 12).unwrap();
            g.inventory
                .iter()
                .flatten()
                .any(|s| &*s.item == "minecraft:stone")
        };
        let pick = |game: &mut Game<'_>| {
            game.lan_guest_packet(
                12,
                S::PickItemFromBlock(play::PickItemFromBlock {
                    pos: [3, 63, 5],
                    include_data: false,
                }),
            );
        };
        pick(game);
        assert!(!has_stone(game), "a cancelled pick gives nothing");
        cancel.store(false, std::sync::atomic::Ordering::Relaxed);
        pick(game);
        assert!(has_stone(game));
        assert_eq!(heard.lock().unwrap().len(), 2);
    });
}

/// `player_break_speed`: a guest's dig reads the speed the mods answer. A mod that raises the
/// speed breaks the block at the stop; a mod that cancels leaves it standing, however long the
/// guest digs on.
#[test]
#[ignore = "daily"]
fn a_mod_changes_or_cancels_a_guests_dig_speed() {
    struct Listen(Heard, Arc<std::sync::atomic::AtomicBool>);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_break_speed(
            &self,
            _: mod_api::HostSide,
            event: &mut mod_api::PlayerBreakSpeedEvent,
        ) -> mod_api::Flow {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {:?}", event.player, event.pos));
            if self.1.load(std::sync::atomic::Ordering::Relaxed) {
                return mod_api::Flow::Cancel;
            }
            event.new_speed = 1000.0;
            mod_api::Flow::Continue
        }
    }
    let heard = Heard::default();
    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(true));
    with_listener(Listen(heard.clone(), cancel.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let stone = game
            .pack
            .assets
            .registry
            .default_state("minecraft:stone")
            .unwrap();
        let pos = [3, 63, 5];
        game.world.set(pos[0], pos[1], pos[2], stone).unwrap();
        let dig = |game: &mut Game<'_>, action: i32| {
            game.lan_guest_packet(
                12,
                S::PlayerAction(play::PlayerAction {
                    action,
                    pos,
                    direction: 1,
                    sequence: 1,
                }),
            );
        };
        // Cancelled: the stop does not break it, and the dig never finishes.
        // START is 0, STOP_DESTROY_BLOCK is 3 (2 aborts the dig).
        dig(game, 0);
        dig(game, 3);
        for _ in 0..5 {
            game.tick().unwrap();
        }
        assert_eq!(game.world.block(pos[0], pos[1], pos[2]), stone);
        // Raised: the stop breaks it at once.
        cancel.store(false, std::sync::atomic::Ordering::Relaxed);
        dig(game, 0);
        dig(game, 3);
        assert_ne!(game.world.block(pos[0], pos[1], pos[2]), stone);
        // Asked at the START's one-hit check, at each of the five ticks of the cancelled dig,
        // at the STOP, then again at the second START and STOP: nine answers in all.
        assert_eq!(heard.lock().unwrap().len(), 9, "asked at each dig step");
    });
}

/// `player_recipe_book_settings_change`: a guest's recipe book flags are stored, and the mods
/// hear a change once; the same flags again change nothing and tell nothing.
#[test]
#[ignore = "daily"]
fn a_guests_recipe_book_change_is_stored_and_told_once() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_recipe_book_settings_change(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerRecipeBookSettingsChangeEvent<'_>,
        ) {
            self.0.lock().unwrap().push(format!(
                "{} {} {}",
                event.player, event.open, event.filtering
            ));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        let change = |game: &mut Game<'_>, open: bool, filtering: bool| {
            // The book settings are read from the guest's inbox by the hub's tick.
            let hub = &mut game.lan.as_mut().unwrap().hub;
            let gi = hub.guests.iter().position(|g| g.conn == 12).unwrap();
            hub.guests.inbox_mut(gi).unwrap().push_back(
                horizon_client::lan::guest::InboxItem::Packet(
                    S::RecipeBookChangeSettings(
                        horizon_protocol::packets::recipes::RecipeBookChangeSettings {
                            book_type: 0,
                            open,
                            filtering,
                        },
                    ),
                    None,
                ),
            );
            game.tick().unwrap();
        };
        let flags = |game: &Game<'_>| {
            let hub = &game.lan.as_ref().unwrap().hub;
            let g = hub.guests.iter().find(|g| g.conn == 12).unwrap();
            (g.recipe_book.open[0], g.recipe_book.filtering[0])
        };
        change(game, true, false);
        assert_eq!(flags(game), (true, false));
        change(game, true, false);
        assert_eq!(
            heard.lock().unwrap().len(),
            1,
            "an unchanged pair tells nothing"
        );
        change(game, true, true);
        assert_eq!(flags(game), (true, true));
        assert_eq!(*heard.lock().unwrap(), ["12 true false", "12 true true"]);
    });
}

/// `menu_slot_take`: a guest taking the result out of a stonecutter's output slot gets the
/// result, and the mods hear the slot, the menu and the block it is of, with the stack taken.
#[test]
#[ignore = "daily"]
fn a_stonecutter_take_tells_the_mods_the_slot_menu_and_stack() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn menu_slot_take(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::MenuSlotTakeEvent<'_>,
        ) {
            self.0.lock().unwrap().push(format!(
                "{} {:?} {} {}",
                event.menu,
                event.pos,
                event.slot,
                event.taken.count()
            ));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let cutter = game
            .pack
            .assets
            .registry
            .default_state("minecraft:stonecutter")
            .unwrap();
        game.world.set(3, 63, 6, cutter).unwrap();
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                g.inventory[0] = Some(horizon_client::items::ItemStack::new("minecraft:stone", 8));
            })
            .unwrap();
        game.lan_guest_packet(
            12,
            S::UseItemOn(play::UseItemOn {
                hand: 0,
                pos: [3, 63, 6],
                face: 1,
                cursor: [0.5, 0.5, 0.5],
                inside: false,
                world_border: false,
                sequence: 1,
            }),
        );
        let window = game.lan.as_ref().unwrap().menus[&12]
            .station
            .as_ref()
            .expect("the stonecutter opened")
            .window;
        let click = |game: &mut Game<'_>, slot: i16| {
            game.lan_guest_packet(
                12,
                S::ContainerClick(play::ContainerClick {
                    container: window,
                    state: 0,
                    slot,
                    button: 0,
                    input: 0,
                    changed: Vec::new(),
                    carried: None,
                }),
            );
        };
        click(game, 29);
        click(game, 0);
        game.lan_guest_packet(
            12,
            S::ContainerButtonClick(play::ContainerButtonClick {
                container: window,
                button: 0,
            }),
        );
        assert!(
            heard.lock().unwrap().is_empty(),
            "placing and selecting take nothing"
        );
        let result = game.lan.as_ref().unwrap().menus[&12]
            .station
            .as_ref()
            .unwrap()
            .menu
            .slot(1)
            .cloned()
            .expect("the result is in the output");
        click(game, 1);
        let hub = &game.lan.as_ref().unwrap().hub;
        let carried = hub
            .guests
            .iter()
            .find(|g| g.conn == 12)
            .unwrap()
            .carried
            .clone();
        assert_eq!(carried.as_ref().map(|s| s.count), Some(result.count));
        let told = heard.lock().unwrap().clone();
        assert!(
            told.iter().any(|t| t == &format!(
                "minecraft:stonecutter Some([3, 63, 6]) 1 {}",
                result.count
            )),
            "no take of the result told: {told:?}"
        );
    });
}

/// `player_open_sign`: a guest's right click on an editable sign opens its editor for them: the
/// sign now allows only that guest to write, and the mods hear the sign and its side.
#[test]
#[ignore = "daily"]
fn a_guests_click_on_a_sign_opens_its_editor_and_tells_the_mods() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_open_sign(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerOpenSignEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {:?} {}", event.name, event.pos, event.front));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let oak = game
            .pack
            .assets
            .registry
            .default_state("minecraft:oak_sign")
            .unwrap();
        let pos = [3, 63, 7];
        game.world.set(pos[0], pos[1], pos[2], oak).unwrap();
        game.world
            .block_entities
            .get_or_insert_with((pos[0], pos[1], pos[2]), || {
                horizon_client::containers::BlockEntity::Sign(Default::default())
            });
        game.lan_guest_packet(
            12,
            S::UseItemOn(play::UseItemOn {
                hand: 0,
                pos,
                face: 1,
                cursor: [0.5, 1.0, 0.5],
                inside: false,
                world_border: false,
                sequence: 1,
            }),
        );
        let editor = match game.world.block_entities.get(&(pos[0], pos[1], pos[2])) {
            Some(horizon_client::containers::BlockEntity::Sign(sign)) => sign.allowed_editor,
            other => panic!("no sign at {pos:?}: {other:?}"),
        };
        assert_eq!(
            editor,
            Some(12),
            "the guest may write on the sign it opened"
        );
        assert_eq!(*heard.lock().unwrap(), ["guest12 [3, 63, 7] true"]);
    });
}

/// `mob_effect_expired`: an effect at its last tick is asked first; a mod's cancel holds it on
/// the guest, asked again each tick, and an allowed expiry removes it.
#[test]
#[ignore = "daily"]
fn a_mod_holds_a_guests_expiring_effect_until_it_allows() {
    struct Listen(Heard, Arc<std::sync::atomic::AtomicBool>);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn mob_effect_expired(
            &self,
            _: &dyn mod_api::Host,
            event: &mut mod_api::MobEffectExpiredEvent,
        ) -> mod_api::Flow {
            self.0.lock().unwrap().push(format!("{}", event.amplifier));
            if self.1.load(std::sync::atomic::Ordering::Relaxed) {
                mod_api::Flow::Cancel
            } else {
                mod_api::Flow::Continue
            }
        }
    }
    let heard = Heard::default();
    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(true));
    with_listener(Listen(heard.clone(), cancel.clone()), |game| {
        let has_speed = |game: &Game<'_>| {
            let hub = &game.lan.as_ref().unwrap().hub;
            let g = hub.guests.iter().find(|g| g.conn == 12).unwrap();
            g.effects.list.iter().any(|e| e.id == "speed")
        };
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                g.effects
                    .add(horizon_client::effects::EffectInstance::new("speed", 1, 2));
            })
            .unwrap();
        game.tick().unwrap();
        assert!(has_speed(game), "a cancelled expiry keeps the effect");
        game.tick().unwrap();
        assert!(has_speed(game), "still held on the next tick");
        assert!(!heard.lock().unwrap().is_empty());
        cancel.store(false, std::sync::atomic::Ordering::Relaxed);
        game.tick().unwrap();
        assert!(!has_speed(game), "an allowed expiry removes the effect");
        assert!(heard.lock().unwrap().iter().all(|a| a == "2"));
    });
}

/// `player_destroy_item`: a guest's pickaxe with its last point of durability breaks on the
/// block it mines: the slot is empty afterwards, and the mods hear the item and the slot.
#[test]
#[ignore = "daily"]
fn a_guests_tool_that_breaks_on_a_block_is_gone_and_the_mods_hear_it() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_destroy_item(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerDestroyItemEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {} {}", event.name, event.item, event.slot));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let stone = game
            .pack
            .assets
            .registry
            .default_state("minecraft:stone")
            .unwrap();
        let pos = [3, 63, 5];
        game.world.set(pos[0], pos[1], pos[2], stone).unwrap();
        let selected = game.lan.as_ref().unwrap().hub.guests[0].selected;
        let mut pickaxe = horizon_client::items::ItemStack::new("minecraft:wooden_pickaxe", 1);
        // A wooden pickaxe lasts 59 uses: one more break wears it out.
        pickaxe.damage = 58;
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| g.inventory[selected] = Some(pickaxe.clone()))
            .unwrap();
        game.lan_guest_packet(
            12,
            S::PlayerAction(play::PlayerAction {
                action: 0,
                pos,
                direction: 1,
                sequence: 1,
            }),
        );
        // The client releases the button at the end of its dig: STOP_DESTROY_BLOCK, then the
        // server's delayed break runs out over the ticks.
        game.lan_guest_packet(
            12,
            S::PlayerAction(play::PlayerAction {
                action: 3,
                pos,
                direction: 1,
                sequence: 2,
            }),
        );
        for _ in 0..400 {
            if game.world.block(pos[0], pos[1], pos[2]) != stone {
                break;
            }
            game.tick().unwrap();
        }
        assert_ne!(
            game.world.block(pos[0], pos[1], pos[2]),
            stone,
            "the stone broke"
        );
        let hub = &game.lan.as_ref().unwrap().hub;
        let g = hub.guests.iter().find(|g| g.conn == 12).unwrap();
        assert_eq!(g.inventory[selected], None, "the worn-out pickaxe is gone");
        assert_eq!(
            *heard.lock().unwrap(),
            ["guest12 minecraft:wooden_pickaxe mainhand"]
        );
    });
}

/// `exp_bottle`: a thrown experience bottle breaks where it lands, and the experience it gives
/// (3 to 11) is awarded as orbs there; the mods are told the same amount.
#[test]
#[ignore = "daily"]
fn a_thrown_experience_bottle_breaks_and_its_orbs_appear_where_it_lands() {
    struct Listen(Arc<Mutex<Vec<u32>>>);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn exp_bottle(&self, _: &mut dyn ServerHost, event: &mut mod_api::ExpBottleEvent) {
            self.0.lock().unwrap().push(event.experience);
        }
    }
    let heard = Arc::new(Mutex::new(Vec::new()));
    with_listener(Listen(heard.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let stone = game
            .pack
            .assets
            .registry
            .default_state("minecraft:stone")
            .unwrap();
        for x in 3..=7 {
            for z in 3..=7 {
                game.world.set(x, 63, z, stone).unwrap();
            }
        }
        game.creative = false;
        game.player = Some(
            horizon_client::motion::PlayerMotion::new(
                game.motion,
                horizon_core::geometry::Vec3::new(5.5, 64.0, 5.5),
            )
            .unwrap(),
        );
        game.previous_position = game.player.as_ref().expect("a player").position;
        game.pitch = 90.0;
        game.use_potion_item(&horizon_client::items::ItemStack::new(
            "minecraft:experience_bottle",
            1,
        ))
        .unwrap();
        for _ in 0..40 {
            game.tick_projectiles_now().unwrap();
        }
        assert!(game.creatures.projectiles.is_empty(), "the bottle landed");
        let told = heard.lock().unwrap().clone();
        assert_eq!(told.len(), 1, "one break, one report");
        assert!((3..=11).contains(&told[0]), "{told:?}");
        let awarded: u32 = game.orbs.iter().map(|o| o.value as u32 * o.count).sum();
        assert_eq!(awarded, told[0], "the orbs hold what the bottle gave");
    });
}

/// `player_velocity`: a guest's jump is synced to their client as its new motion, and the mods
/// hear the velocity that was sent, once; the guest's own motion holds the same upward speed.
#[test]
#[ignore = "daily"]
fn a_guests_synced_motion_is_told_to_the_mods_as_sent() {
    struct Listen(Arc<Mutex<Vec<f64>>>);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_velocity(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerVelocityEvent<'_>,
        ) {
            self.0.lock().unwrap().push(event.velocity[1]);
        }
    }
    let heard = Arc::new(Mutex::new(Vec::new()));
    with_listener(Listen(heard.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        game.guest_jump(12, [3.0, 64.0, 5.0], 0.0);
        // The jump's motion is synced when the guest's velocity was marked, as a hurt marks it.
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                if let Some(body) = g.motion.as_mut() {
                    body.health.sync_velocity = true;
                }
            })
            .unwrap();
        game.tick().unwrap();
        let hub = &game.lan.as_ref().unwrap().hub;
        let g = hub.guests.iter().find(|g| g.conn == 12).unwrap();
        let motion = g.motion.as_ref().expect("the guest has a body");
        let told = heard.lock().unwrap().clone();
        assert_eq!(
            told,
            [motion.velocity.y],
            "the synced motion is the guest's motion"
        );
        assert!(told[0] > 0.0, "{told:?}");
    });
}

/// `player_exp_cooldown_change`: a guest's pickup of an orb at their feet takes the orb and sets
/// their pickup cooldown to two ticks, which the mods hear.
#[test]
#[ignore = "daily"]
fn a_guests_orb_pickup_sets_the_xp_cooldown_and_tells_the_mods() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_exp_cooldown_change(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerExpCooldownChangeEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {}", event.name, event.ticks));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let at = game.lan.as_ref().unwrap().hub.guests[0].position;
        let tag = horizon_core::nbt::Tag::compound([
            ("UUID", horizon_core::nbt::Tag::IntArray(vec![0, 0, 0, 9])),
            (
                "Pos",
                horizon_core::nbt::Tag::List(
                    at.iter()
                        .map(|v| horizon_core::nbt::Tag::Double(v.to_bits()))
                        .collect(),
                ),
            ),
            ("Value", horizon_core::nbt::Tag::Short(3)),
            ("Age", horizon_core::nbt::Tag::Short(0)),
            ("Health", horizon_core::nbt::Tag::Short(5)),
            ("NoGravity", horizon_core::nbt::Tag::Byte(1)),
        ]);
        game.load_orb(tag, Some([0, 0, 0, 9]));
        assert_eq!(game.orbs.len(), 1);
        game.tick().unwrap();
        assert!(game.orbs.is_empty(), "the guest took the orb");
        let hub = &game.lan.as_ref().unwrap().hub;
        assert_eq!(hub.guests[0].conn, 12);
        assert_eq!(game.lan.as_ref().unwrap().play[&12].xp_delay, 2);
        assert_eq!(*heard.lock().unwrap(), ["guest12 2"]);
    });
}

/// `firework_explode`: a guest's rocket flies, and it explodes once its life is over; the mods
/// hear the rocket and the bursts it had, and the rocket is gone.
#[test]
#[ignore = "daily"]
fn a_guests_rocket_explodes_once_and_the_mods_hear_it() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn firework_explode(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::FireworkExplodeEvent,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {}", event.entity, event.bursts));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let stone = game
            .pack
            .assets
            .registry
            .default_state("minecraft:stone")
            .unwrap();
        game.world.set(3, 63, 5, stone).unwrap();
        let selected = game.lan.as_ref().unwrap().hub.guests[0].selected;
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                g.inventory[selected] = Some(horizon_client::items::ItemStack::new(
                    "minecraft:firework_rocket",
                    1,
                ));
            })
            .unwrap();
        // A rocket launches from a block it is used on (FireworkRocketItem.useOn); used in the
        // air it does nothing unless the player is gliding.
        game.lan_guest_packet(
            12,
            S::UseItemOn(play::UseItemOn {
                hand: 0,
                pos: [3, 63, 5],
                face: 1,
                cursor: [0.5, 1.0, 0.5],
                inside: false,
                world_border: false,
                sequence: 1,
            }),
        );
        game.tick().unwrap();
        assert!(!game.rockets.is_empty(), "the rocket was launched");
        for _ in 0..200 {
            if game.rockets.is_empty() {
                break;
            }
            game.tick().unwrap();
        }
        assert!(game.rockets.is_empty(), "the rocket exploded");
        assert_eq!(heard.lock().unwrap().len(), 1, "one explosion, one report");
    });
}

/// `hopper_inventory_search`: a hopper pushing into the chest below asks the mods which container
/// it searches, and the stack moves into that chest.
#[test]
#[ignore = "daily"]
fn a_hopper_pushing_into_a_chest_tells_the_mods_which_chest() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn hopper_inventory_search(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::HopperInventorySearchEvent,
        ) {
            self.0.lock().unwrap().push(format!(
                "{:?} {:?} {:?}",
                event.hopper, event.container, event.entity
            ));
        }
    }
    let heard = Heard::default();
    let mods: mod_api::Mods =
        vec![ModEntry::new("coverage", Box::new(Listen(heard.clone())))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        crate::game::native_entity_refs::tests::with_game(|game| {
            game.world
                .chunks
                .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
            let base = game
                .pack
                .assets
                .registry
                .default_state("minecraft:hopper")
                .unwrap();
            let facing_down = game.with_props(base, &[("facing", "down")]).unwrap();
            game.world.set(8, 64, 8, facing_down).unwrap();
            let chest = game
                .pack
                .assets
                .registry
                .default_state("minecraft:chest")
                .unwrap();
            game.world.set(8, 63, 8, chest).unwrap();
            game.hoppers
                .insert((8, 64, 8), crate::game::machines::HopperState::default());
            game.world.block_entities.insert(
                (8, 64, 8),
                horizon_client::containers::BlockEntity::Chest(vec![
                    Some(horizon_client::items::ItemStack::new("minecraft:stone", 1)),
                    None,
                    None,
                    None,
                    None,
                ]),
            );
            game.world.block_entities.insert(
                (8, 63, 8),
                horizon_client::containers::BlockEntity::Chest(vec![None; 27]),
            );
            game.tick_hopper((8, 64, 8));
            let Some(horizon_client::containers::BlockEntity::Chest(below)) =
                game.world.block_entities.get(&(8, 63, 8))
            else {
                panic!("the chest is still there");
            };
            let moved: Vec<_> = below
                .iter()
                .flatten()
                .map(|s| (s.item.to_string(), s.count))
                .collect();
            assert_eq!(moved, [("minecraft:stone".to_string(), 1)]);
        });
    });
    assert_eq!(*heard.lock().unwrap(), ["[8, 64, 8] Some([8, 63, 8]) None"]);
}

/// `player_recipe_book_click`: a guest's recipe book asks for a known recipe to be placed in their
/// grid; the mods hear the recipe, and the grid gets its ingredients from the inventory.
#[test]
#[ignore = "daily"]
fn a_guests_recipe_book_click_places_the_recipe_and_tells_the_mods() {
    struct Listen(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Listen {
        fn player_recipe_book_click(
            &self,
            _: &mut dyn ServerHost,
            event: &mut mod_api::PlayerRecipeBookClickEvent<'_>,
        ) {
            self.0
                .lock()
                .unwrap()
                .push(format!("{} {} {}", event.name, event.recipe, event.all));
        }
    }
    let heard = Heard::default();
    with_listener(Listen(heard.clone()), |game| {
        game.set_allow_commands(true);
        game.run_command("recipe give guest12 minecraft:stick");
        let display = game
            .res
            .stations()
            .recipe_index
            .display_ids("minecraft:stick")
            .start;
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                g.inventory[0] = Some(horizon_client::items::ItemStack::new(
                    "minecraft:oak_planks",
                    2,
                ));
            })
            .unwrap();
        game.lan_guest_packet(
            12,
            S::PlaceRecipe(horizon_protocol::packets::recipes::PlaceRecipe {
                container: 0,
                recipe: display,
                use_max: false,
            }),
        );
        let planks_in_grid: u32 = (1..=4)
            .filter_map(|slot| guest_slot(game, 12, slot))
            .map(|s| s.count)
            .sum();
        assert_eq!(planks_in_grid, 2, "the recipe's planks are in the grid");
        let planks_left: u32 = game
            .lan
            .as_ref()
            .unwrap()
            .hub
            .guests
            .iter()
            .find(|g| g.conn == 12)
            .unwrap()
            .inventory
            .iter()
            .flatten()
            .filter(|s| &*s.item == "minecraft:oak_planks")
            .map(|s| s.count)
            .sum();
        assert_eq!(planks_left, 0, "the planks left the inventory");
        assert_eq!(*heard.lock().unwrap(), ["guest12 minecraft:stick false"]);
    });
}
