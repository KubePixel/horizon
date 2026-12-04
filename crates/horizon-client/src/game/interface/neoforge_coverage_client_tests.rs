#![cfg(test)]
//! Behaviour tests for the client-rendering hooks that had none (the package
//! `docs/design/mod-api/test-packages/client-rendering.md`): a test mod listens through the real
//! route, the engine runs its own code path without a renderer, and each test asserts what the
//! engine did with the answer (the chat it sent, the depth it asked the device for, the pose it
//! drew with), not that a listener ran.
use crate::game::Game;
use crate::game::native_entity_refs::tests::{with_client_game, with_game};
use crate::game::execution_role::ExecutionRole;
use horizon_protocol::{
    connection::ConnReader,
    packets::play::{self, Clientbound, Serverbound},
};
use mod_api::{
    ClientHost, ConfigureMainRenderTargetEvent, Flow, Hooks, MainTargetRequest, ModEntry,
    RegistrationContext, ShaderParamsEvent,
};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

const OVERWORLD: &str = "minecraft:overworld";

/// The chat line the client sent to the server, if one arrived within the read timeout.
fn sent_chat(reader: &mut ConnReader) -> Option<String> {
    let (id, bytes) = reader.recv().ok()?;
    match Serverbound::decode(id, &bytes).ok()? {
        Serverbound::Chat(chat) => Some(chat.message),
        _ => None,
    }
}

/// `ClientChatEvent`: a mod's rewrite is the message the server receives, and a cancelled
/// message is never sent. Without a mod the typed text goes out as it is.
#[test]
#[ignore = "daily"]
fn a_mod_rewrites_or_cancels_the_chat_the_server_receives() {
    struct Censor;
    #[mod_api::__subscriptions]
    impl Hooks for Censor {
        fn client_chat(
            &self,
            _: &mut dyn ClientHost,
            event: &mut mod_api::ClientChatEvent<'_>,
        ) -> Flow {
            match event.original_message {
                "rewrite" => {
                    *event.message = "rewritten".to_owned();
                    Flow::Continue
                }
                "cancel" => Flow::Cancel,
                _ => Flow::Continue,
            }
        }
    }
    let mods: mod_api::Mods = vec![ModEntry::new("censor", Box::new(Censor))].into();
    mod_platform::testing::with_mods(mods, || {
        with_game(|game| {
            let (mut reader, _writer) = crate::game::remote::tests::connect_menu_test(game);
            reader
                .set_read_timeout(Some(Duration::from_secs(1)))
                .unwrap();
            while reader.recv().is_ok() {}
            game.settings.chat_visibility = 0;

            game.send_chat_from_screen("hello");
            assert_eq!(sent_chat(&mut reader).as_deref(), Some("hello"));

            game.send_chat_from_screen("rewrite");
            assert_eq!(sent_chat(&mut reader).as_deref(), Some("rewritten"));

            game.send_chat_from_screen("cancel");
            assert!(
                reader.recv().unwrap_err().is_timed_out(),
                "a cancelled chat line sends nothing to the server"
            );
        });
    });
}

/// `ConfigureMainRenderTargetEvent`: a mod's stencil request reaches the main target's depth
/// choice, so the device is asked for the depth-stencil format; with no request the target keeps
/// vanilla's plain depth. The registry is process-wide, so each case runs in its own process.
#[test]
#[ignore = "daily"]
fn a_mod_asks_for_the_stencil_and_the_main_target_asks_the_device_for_it() {
    crate::game::in_own_process(
        "game::neoforge_coverage_client_tests::a_mod_asks_for_the_stencil_and_the_main_target_asks_the_device_for_it",
        || {
            struct Stencil;
            #[mod_api::__subscriptions]
            impl Hooks for Stencil {
                fn configure_main_render_target(
                    &self,
                    _: &RegistrationContext,
                    event: &mut ConfigureMainRenderTargetEvent<'_>,
                ) {
                    event.requests.push(MainTargetRequest::Stencil);
                }
            }
            let mods: mod_api::Mods = vec![ModEntry::new("stencil", Box::new(Stencil))].into();
            mod_platform::testing::with_mods(mods, || {
                crate::game::mods::register_main_target(ExecutionRole::Client);
            });
            assert!(horizon_client_render::main_target::stencil_requested());
            let adapter = wgpu::Features::all();
            assert!(
                horizon_client_render::main_target::wanted_features(adapter)
                    .contains(wgpu::Features::DEPTH32FLOAT_STENCIL8),
                "the device is asked for the stencil format"
            );
            assert_eq!(
                horizon_client_render::main_target::depth_format(
                    horizon_client_render::main_target::stencil_requested(),
                    adapter,
                ),
                horizon_client_render::main_target::STENCIL_DEPTH,
            );
        },
    );
}

#[test]
#[ignore = "daily"]
fn without_a_mod_the_main_target_keeps_vanilla_depth() {
    crate::game::in_own_process(
        "game::neoforge_coverage_client_tests::without_a_mod_the_main_target_keeps_vanilla_depth",
        || {
            mod_platform::testing::with_mods(Vec::<ModEntry>::new().into(), || {
                crate::game::mods::register_main_target(ExecutionRole::Client);
            });
            assert!(!horizon_client_render::main_target::stencil_requested());
            assert_eq!(
                horizon_client_render::main_target::wanted_features(wgpu::Features::all()),
                wgpu::Features::empty(),
            );
        },
    );
}

/// `shader_params`: the engine hands the frame's values to the pack with `partial` as the mod
/// saw it, and a non-finite value reads as 0. Slots nobody wrote stay 0.
#[test]
#[ignore = "daily"]
fn a_mod_fills_the_shader_pack_slots_and_non_finite_values_read_as_zero() {
    struct Params;
    #[mod_api::__subscriptions]
    impl Hooks for Params {
        fn shader_params(&self, _: &dyn ClientHost, event: &mut ShaderParamsEvent<'_>) {
            event.params[0] = [event.partial, 2.0, 3.0, 4.0];
            event.params[7] = [f32::NAN, 5.0, f32::INFINITY, 6.0];
        }
    }
    let mods: mod_api::Mods = vec![ModEntry::new("params", Box::new(Params))].into();
    mod_platform::testing::with_mods(mods, || {
        with_game(|game| {
            let params = game.native_shader_params_now(0.25);
            assert_eq!(params[0], [0.25, 2.0, 3.0, 4.0]);
            assert_eq!(params[7], [0.0, 5.0, 0.0, 6.0]);
            assert_eq!(params[1], [0.0; 4]);
        });
    });
}

/// A play login from the server, as the connected test client receives it.
fn login(game: &mut Game<'_>, player_id: i32) {
    game.handle_packet(Clientbound::Login(play::Login {
        player_id,
        hardcore: false,
        levels: vec![OVERWORLD.into()],
        max_players: 1,
        chunk_radius: 8,
        simulation_distance: 8,
        reduced_debug_info: false,
        show_death_screen: true,
        limited_crafting: false,
        spawn: spawn_info(OVERWORLD, 0),
        online_mode: false,
        enforces_secure_chat: false,
    }))
    .unwrap();
}

fn spawn_info(dimension: &str, game_type: i32) -> play::SpawnInfo {
    play::SpawnInfo {
        dimension_type: 0,
        dimension: dimension.to_owned(),
        seed: 0,
        game_type,
        previous_game_type: None,
        debug: false,
        flat: true,
        last_death: None,
        portal_cooldown: 0,
        sea_level: 63,
    }
}

/// `ClientPlayerNetworkEvent.LoggingIn`: the login the client accepted carries the server's
/// entity id and the local profile, and the level is already entered when mods hear it.
#[test]
#[ignore = "daily"]
fn a_mod_hears_the_client_log_in_with_its_entity_and_profile_once() {
    let heard = Heard::default();
    let mods: mod_api::Mods = vec![ModEntry::new("login", Box::new(Logins(heard.clone())))].into();
    mod_platform::testing::with_mods(mods, || {
        with_client_game(|game| {
            crate::game::remote::tests::connect_menu_test(game);
            // The profile comes from the join event the connection thread sends, not from the
            // menu handshake the test skips.
            game.remote.as_mut().unwrap().profile = 42;
            login(game, 7);
            assert_eq!(game.remote.as_ref().unwrap().entity_id, 7);
            assert_eq!(*heard.0.lock().unwrap(), ["login 7 42".to_owned()]);
        });
    });
}

/// Records what each client lifecycle hook was told, in order.
#[derive(Clone, Default)]
struct Heard(Arc<Mutex<Vec<String>>>);

struct Logins(Heard);
#[mod_api::__subscriptions]
impl Hooks for Logins {
    fn client_player_logging_in(
        &self,
        _: &mut dyn ClientHost,
        event: &mut mod_api::ClientPlayerLoggingInEvent,
    ) {
        self.0.0.lock().unwrap().push(format!("login {} {}", event.player_id, event.uuid));
    }
}

/// A client in a level with a local player (entity 7, profile 42), connected through the menu
/// handshake; the profile is set the way the join event sets it.
fn joined_client(game: &mut Game<'_>) {
    crate::game::remote::tests::connect_menu_test(game);
    game.remote.as_mut().unwrap().profile = 42;
    login(game, 7);
    // A teleport places the local player in the level.
    position(game);
}

fn position(game: &mut Game<'_>) {
    game.handle_packet(Clientbound::PlayerPosition(play::PlayerPosition {
        teleport: 1,
        position: [0.5, 65.0, 0.5],
        delta: [0.0; 3],
        yaw: 0.0,
        pitch: 0.0,
        relatives: 0,
    }))
    .unwrap();
}

/// `ClientPlayerNetworkEvent.Clone`: a respawn replaces the local player; the hook hears the old
/// and new entity ids, the profile, whether the player died and whether the dimension changed.
#[test]
#[ignore = "daily"]
fn a_mod_hears_the_respawn_replace_the_local_player_with_its_death_and_dimension() {
    struct Clones(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Clones {
        fn client_player_clone(
            &self,
            _: &mut dyn ClientHost,
            event: &mut mod_api::ClientPlayerCloneEvent,
        ) {
            self.0.0.lock().unwrap().push(format!(
                "clone {} {} {} {} {}",
                event.old_id, event.new_id, event.uuid, event.died, event.dimension_changed
            ));
        }
    }
    let heard = Heard::default();
    let mods: mod_api::Mods = vec![ModEntry::new("clone", Box::new(Clones(heard.clone())))].into();
    mod_platform::testing::with_mods(mods, || {
        with_client_game(|game| {
            joined_client(game);
            game.handle_packet(Clientbound::Respawn(play::Respawn {
                spawn: spawn_info(OVERWORLD, 0),
                keep: 0,
            }))
            .unwrap();
            assert_eq!(game.remote.as_ref().unwrap().entity_id, 7);
            assert_eq!(game.remote.as_ref().unwrap().health.0, 20.0);
            position(game);
            game.handle_packet(Clientbound::SetHealth(play::SetHealth {
                health: 0.0,
                food: 20,
                saturation: 5.0,
            }))
            .unwrap();
            game.handle_packet(Clientbound::Respawn(play::Respawn {
                spawn: spawn_info("minecraft:the_end", 0),
                keep: 0,
            }))
            .unwrap();
            assert_eq!(
                *heard.0.lock().unwrap(),
                [
                    "clone 7 7 42 false false".to_owned(),
                    "clone 7 7 42 true true".to_owned(),
                ]
            );
        });
    });
}

/// `ClientPlayerChangeGameTypeEvent`: the local player's listed game mode changes; the hook
/// hears the old and new mode, and the tab list then holds the new one.
#[test]
#[ignore = "daily"]
fn a_mod_hears_the_local_players_game_mode_change_and_the_tab_list_takes_it() {
    struct Modes(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Modes {
        fn client_player_change_game_type(
            &self,
            _: &mut dyn ClientHost,
            event: &mut mod_api::ClientPlayerChangeGameTypeEvent,
        ) {
            self.0.0.lock().unwrap().push(format!(
                "mode {} {} {} {}",
                event.player_id, event.player_uuid, event.current_game_type, event.new_game_type
            ));
        }
    }
    let heard = Heard::default();
    let mods: mod_api::Mods = vec![ModEntry::new("modes", Box::new(Modes(heard.clone())))].into();
    mod_platform::testing::with_mods(mods, || {
        with_client_game(|game| {
            joined_client(game);
            game.handle_packet(Clientbound::PlayerInfoUpdate(play::PlayerInfoUpdate {
                actions: 1, // add player
                entries: vec![play::PlayerInfo {
                    uuid: 42,
                    name: Some("Me".into()),
                    listed: Some(true),
                    ..Default::default()
                }],
            }))
            .unwrap();
            game.handle_packet(Clientbound::PlayerInfoUpdate(play::PlayerInfoUpdate {
                actions: 4, // update game mode
                entries: vec![play::PlayerInfo {
                    uuid: 42,
                    game_mode: Some(1),
                    ..Default::default()
                }],
            }))
            .unwrap();
            assert_eq!(*heard.0.lock().unwrap(), ["mode 7 42 0 1".to_owned()]);
            let listed = game.remote.as_ref().unwrap().listed_tab_players();
            assert_eq!(listed.iter().find(|p| p.uuid == 42).map(|p| p.game_mode), Some(1));
        });
    });
}

/// `ClientPlayerNetworkEvent.LoggingOut` and `client_disconnecting`: leaving the server tells
/// the logging-out hook the player, then the connection is discarded and the disconnecting hook
/// hears it, in that order; the remote connection is gone afterwards.
#[test]
#[ignore = "daily"]
fn leaving_the_server_tells_mods_the_player_is_logging_out_then_disconnecting() {
    struct Leaving(Heard);
    #[mod_api::__subscriptions]
    impl Hooks for Leaving {
        fn client_player_logging_out(
            &self,
            _: &mut dyn ClientHost,
            event: &mut mod_api::ClientPlayerLoggingOutEvent,
        ) {
            self.0.0.lock().unwrap().push(format!(
                "out {:?} {:?}",
                event.player_id, event.uuid
            ));
        }
        fn client_disconnecting(
            &self,
            _: &dyn ClientHost,
            _: &mut mod_api::ClientDisconnectingEvent,
        ) {
            self.0.0.lock().unwrap().push("disconnecting".to_owned());
        }
    }
    let heard = Heard::default();
    let mods: mod_api::Mods = vec![ModEntry::new("leave", Box::new(Leaving(heard.clone())))].into();
    mod_platform::testing::with_mods(mods, || {
        with_client_game(|game| {
            joined_client(game);
            game.leave_server(None).unwrap();
            assert!(game.remote.is_none(), "the connection is discarded");
            assert_eq!(
                *heard.0.lock().unwrap(),
                [
                    "out Some(7) Some(42)".to_owned(),
                    "disconnecting".to_owned(),
                ]
            );
        });
    });
}

/// `client_started`: the hook fires once for a client process, and a second start in the same
/// process does not fire it again.
#[test]
#[ignore = "daily"]
fn client_started_fires_for_the_client_and_not_for_a_splitscreen_guest() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct Started(Arc<AtomicUsize>);
    #[mod_api::__subscriptions]
    impl Hooks for Started {
        fn client_started(&self, _: &mut dyn ClientHost, _: &mut mod_api::ClientStartedEvent) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }
    let count = Arc::new(AtomicUsize::new(0));
    let mods: mod_api::Mods = vec![ModEntry::new("started", Box::new(Started(count.clone())))].into();
    mod_platform::testing::with_mods(mods, || {
        with_client_game(|game| {
            game.options.split_guest = true;
            game.native_client_started();
            assert_eq!(count.load(Ordering::SeqCst), 0, "a splitscreen guest is not the client");
            game.options.split_guest = false;
            game.native_client_started();
            assert_eq!(count.load(Ordering::SeqCst), 1);
        });
    });
}

/// `ClientPauseChangeEvent.Pre` and `.Post`: opening a pausing screen proposes a pause. A mod
/// that cancels the proposal keeps the game running and hears no Post; without it the pause is
/// taken and Post hears it, and closing the screen resumes with both hooks again.
#[test]
#[ignore = "daily"]
fn a_pause_proposal_is_taken_unless_a_mod_cancels_it() {
    use std::sync::atomic::{AtomicBool, Ordering};
    struct Pausing {
        heard: Heard,
        cancel: Arc<AtomicBool>,
    }
    #[mod_api::__subscriptions]
    impl Hooks for Pausing {
        fn client_pause_change_pre(
            &self,
            _: &mut dyn ClientHost,
            event: &mut mod_api::ClientPauseChangePreEvent,
        ) -> Flow {
            self.heard.0.lock().unwrap().push(format!("pre {}", event.paused));
            if self.cancel.load(Ordering::SeqCst) {
                Flow::Cancel
            } else {
                Flow::Continue
            }
        }
        fn client_pause_change_post(
            &self,
            _: &mut dyn ClientHost,
            event: &mut mod_api::ClientPauseChangePostEvent,
        ) {
            self.heard.0.lock().unwrap().push(format!("post {}", event.paused));
        }
    }
    let heard = Heard::default();
    let cancel = Arc::new(AtomicBool::new(false));
    let mods: mod_api::Mods = vec![ModEntry::new(
        "pause",
        Box::new(Pausing {
            heard: heard.clone(),
            cancel: cancel.clone(),
        }),
    )]
    .into();
    mod_platform::testing::with_mods(mods, || {
        with_client_game(|game| {
            use crate::game::Screen;
            game.screen = Screen::Paused;
            game.pause_menu = true;
            game.sync_pause_change();
            assert!(game.pause, "the pause is taken");
            assert_eq!(*heard.0.lock().unwrap(), ["pre true".to_owned(), "post true".to_owned()]);

            game.screen = Screen::Playing;
            game.sync_pause_change();
            assert!(!game.pause, "closing the menu resumes");

            cancel.store(true, Ordering::SeqCst);
            game.screen = Screen::Paused;
            game.sync_pause_change();
            assert!(!game.pause, "a cancelled proposal keeps the game running");
            assert_eq!(
                *heard.0.lock().unwrap(),
                [
                    "pre true".to_owned(),
                    "post true".to_owned(),
                    "pre false".to_owned(),
                    "post false".to_owned(),
                    "pre true".to_owned(),
                ]
            );
        });
    });
}
