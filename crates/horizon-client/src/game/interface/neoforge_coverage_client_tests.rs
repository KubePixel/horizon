#![cfg(test)]
//! Behaviour tests for the client-rendering hooks that had none (the package
//! `docs/design/mod-api/test-packages/client-rendering.md`): a test mod listens through the real
//! route, the engine runs its own code path without a renderer, and each test asserts what the
//! engine did with the answer (the chat it sent, the depth it asked the device for, the pose it
//! drew with), not that a listener ran.
use crate::game::native_entity_refs::tests::with_game;
use crate::game::execution_role::ExecutionRole;
use horizon_protocol::{
    connection::ConnReader,
    packets::play::Serverbound,
};
use mod_api::{
    ClientHost, ConfigureMainRenderTargetEvent, Flow, Hooks, MainTargetRequest, ModEntry,
    RegistrationContext, ShaderParamsEvent,
};
use std::time::Duration;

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
