//! A mod's general entity (`Registrar::declare_general_entity`) crosses the
//! network like any registered entity type: the server describes its rows to
//! the entity tracker, and a remote client names its wire id back, then
//! follows its moves and its removal.
use crate::game::general::{GeneralEntityRecord, GeneralTypeEnvelope};
use horizon_client::lan::entity::States;
use horizon_protocol::packets::play::{self, Clientbound as C};

/// Declares `mymod:drone`, tracked 2 chunks away and updated every 4 ticks.
struct Drones;

#[mod_api::__subscriptions]
impl mod_api::Hooks for Drones {
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        r.declare_general_entity(
            "drone",
            mod_api::GeneralEntityCategory::Misc,
            0.5,
            0.5,
            mod_api::GeneralSavePolicy::Save,
            true,
            2,
            4,
            1,
            &[],
        )
        .unwrap();
    }
}

/// `test` with the drone mod installed. The registration phase is scoped
/// around the whole fixture: the harness re-runs the mods' `register` while
/// the game builds, and a general type is only declared while that phase is
/// current.
fn with_drones(test: impl FnOnce()) {
    with_mod(Box::new(Drones), test);
}

/// `test` with `hooks` installed as `mymod`, in the registration phase as [`with_drones`].
fn with_mod(hooks: Box<dyn mod_api::Hooks>, test: impl FnOnce()) {
    mod_platform::__private::initialize().expect("test registration requires the mod API runtime");
    let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::Registration);
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("mymod", hooks)].into();
    mod_platform::testing::with_mods(mods, test);
}

#[test]
#[ignore = "daily"]
fn a_hosts_general_entity_is_described_to_its_tracker() {
    with_drones(|| {
        crate::game::native_guest_turn_tests::with_guests(|game| {
            let uuid = [1, 2, 3, 4];
            let tag = GeneralEntityRecord {
                position: [3.5, 64.0, 5.5],
                velocity: [0.25, 0.0, 0.0],
                rotation: [90.0, 10.0],
                uuid,
                envelope: GeneralTypeEnvelope {
                    type_key: "mymod:drone".into(),
                    payload_version: 1,
                    payload_bytes: Vec::new(),
                },
                passengers: Vec::new(),
            }
            .to_tag();
            assert!(game.load_general_tree(tag, None).is_ok());
            let id = game.resident_entities.general.rows[0].id;
            let mut states = States::default();
            game.lan_object_states(&mut states, false, 0);
            game.lan_entity_uuids(&mut states);
            let e = (states.as_slice().iter())
                .find(|e| e.id == id as i32)
                .expect("the general entity is tracked");
            assert_eq!(e.kind, "mymod:drone");
            assert_eq!(e.position, [3.5, 64.0, 5.5]);
            assert_eq!(e.velocity, [0.25, 0.0, 0.0]);
            assert_eq!((e.yaw, e.pitch), (90.0, 10.0));
            assert_eq!(e.uuid, horizon_client::lan::playerdata::ints_uuid(uuid));
            assert_eq!(
                horizon_client::lan::tracking::settings(&e.kind),
                (2, 4, true)
            );
        });
    });
}

#[test]
#[ignore = "daily"]
fn a_remote_client_spawns_moves_and_removes_a_general_entity() {
    with_drones(|| {
        crate::game::native_entity_refs::tests::with_client_game(|game| {
            let (client, _server) = horizon_protocol::connection::Pipe::pair();
            game.connect_local(client, "general-entity-test").unwrap();
            let registered = (game.remote.as_ref().unwrap().builtin)
                .get("minecraft:entity_type")
                .unwrap()
                .names
                .len();
            let id = 42;
            // The first id after the built-in registry's: the mods' only general type.
            game.handle_packet(C::AddEntity(play::AddEntity {
                id,
                uuid: 7,
                kind: registered as i32,
                position: [1.0, 70.0, 2.0],
                velocity: [0.0; 3],
                pitch: 0,
                yaw: 0,
                head_yaw: 0,
                data: 0,
            }))
            .unwrap();
            let tracked = |game: &crate::game::Game<'_>| {
                (game.remote.as_ref().unwrap().entities.get(&id))
                    .map(|t| (t.kind.clone(), t.position))
            };
            assert_eq!(
                tracked(game),
                Some(("mymod:drone".to_owned(), [1.0, 70.0, 2.0]))
            );
            // One block east, as the server's 1/4096 delta.
            game.handle_packet(C::MoveEntityPos(play::MoveEntityPos(play::MoveEntity {
                id,
                delta: Some(play::VecDelta::Linear([4096, 0, 0])),
                rotation: None,
                on_ground: false,
            })))
            .unwrap();
            assert_eq!(
                tracked(game),
                Some(("mymod:drone".to_owned(), [2.0, 70.0, 2.0]))
            );
            game.handle_packet(C::RemoveEntities(play::RemoveEntities { ids: vec![id] }))
                .unwrap();
            assert_eq!(tracked(game), None);
        });
    });
}

/// Keeps every frame it is asked for and draws a stone quad a block wide at the entity's feet.
#[derive(Default)]
struct Recorder(std::sync::Mutex<Vec<mod_api::EntityRenderState>>);

impl mod_api::EntityRenderer for Recorder {
    fn submit(
        &self,
        entity: &mod_api::EntityRenderState,
        draw: &mut dyn mod_api::BlockEntityDrawContext,
    ) -> Result<(), String> {
        self.0.lock().unwrap().push(*entity);
        let corners = [
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
        ];
        draw.quad("block/stone", corners, [0.0, 0.0, 16.0, 16.0], 0xFF_FFFF);
        Ok(())
    }
}

/// The drone mod with a client renderer for `mymod:drone`.
struct DrawnDrones(std::sync::Arc<Recorder>);

#[mod_api::__subscriptions]
impl mod_api::Hooks for DrawnDrones {
    fn register(&self, r: &mut dyn mod_api::Registrar, context: &mod_api::RegistrationContext) {
        mod_api::Hooks::register(&Drones, r, context);
    }
    fn register_entity_renderers(
        &self,
        _: &mod_api::RegistrationContext,
        event: &mut mod_api::RegisterEntityRenderersEvent<'_>,
    ) {
        (event.renderers).register("mymod:drone".into(), self.0.clone());
    }
}

/// A remote client draws a tracked general entity with its type's registered renderer, at the
/// position and yaw it eased to over the server's move (three steps, as the client's other
/// entities without a handler of their own), blended by the frame's partial tick. In a child
/// process: the registrations are kept once per process.
#[test]
#[ignore = "daily"]
fn a_remote_client_draws_a_general_entity_with_its_registered_renderer() {
    const TEST: &str = "a_remote_client_draws_a_general_entity_with_its_registered_renderer";
    if std::env::var_os("HORIZON_GENERAL_RENDERER_CHILD").is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                &format!("game::remote::native_entity_tests::general_entity_tests::{TEST}"),
                "--include-ignored",
                "--nocapture",
            ])
            .env("HORIZON_GENERAL_RENDERER_CHILD", "1")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    let recorder = std::sync::Arc::new(Recorder::default());
    with_mod(Box::new(DrawnDrones(recorder.clone())), || {
        crate::game::mods::register_entity_renderers(
            crate::game::execution_role::ExecutionRole::Client,
        );
        crate::game::native_entity_refs::tests::with_client_game(|game| {
            game.resolve_entity_renderers();
            let (client, _server) = horizon_protocol::connection::Pipe::pair();
            game.connect_local(client, "general-renderer-test").unwrap();
            let registered = (game.remote.as_ref().unwrap().builtin)
                .get("minecraft:entity_type")
                .unwrap()
                .names
                .len();
            let id = 42;
            game.handle_packet(C::AddEntity(play::AddEntity {
                id,
                uuid: 7,
                kind: registered as i32,
                position: [1.0, 70.0, 2.0],
                velocity: [0.0; 3],
                pitch: 0,
                yaw: 0,
                head_yaw: 0,
                data: 0,
            }))
            .unwrap();
            // One block east, turned to yaw 90 (64 of 256).
            game.handle_packet(C::MoveEntityPosRot(play::MoveEntityPosRot(
                play::MoveEntity {
                    id,
                    delta: Some(play::VecDelta::Linear([4096, 0, 0])),
                    rotation: Some((64, 0)),
                    on_ground: false,
                },
            )))
            .unwrap();
            game.tick_remote_entities(true);
            let camera = glam::DVec3::new(0.0, 70.0, -4.0);
            let mut out = Vec::new();
            game.mob_geometry(camera, 0.5, &mut out);
            let frames = recorder.0.lock().unwrap().clone();
            assert_eq!(frames.len(), 1, "drawn once: {frames:?}");
            let frame = frames[0];
            assert_eq!((frame.id, frame.partial), (42, 0.5));
            // One step of three toward x = 2 and yaw 90: x from 1 to 4/3 (7/6 at half the
            // tick), yaw from 0 to 30 (15), and one tick lived (1.5).
            assert!((frame.yaw - 15.0).abs() < 1e-4, "yaw {}", frame.yaw);
            assert!((frame.age - 1.5).abs() < 1e-6, "age {}", frame.age);
            assert_eq!(out.len(), 4, "the renderer's quad alone: {out:?}");
            let min = |axis: usize| (out.iter().map(|v| v.pos[axis])).fold(f32::MAX, f32::min);
            let feet = [7.0 / 6.0, 70.0, 2.0];
            for axis in 0..3 {
                let at = feet[axis] - camera[axis];
                assert!(
                    (f64::from(min(axis)) - at).abs() < 1e-4,
                    "axis {axis}: {out:?}"
                );
            }
        });
    });
}
