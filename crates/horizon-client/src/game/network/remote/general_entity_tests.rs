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
    mod_platform::__private::initialize().expect("test registration requires the mod API runtime");
    let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::Registration);
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("mymod", Box::new(Drones))].into();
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
            assert_eq!(horizon_client::lan::tracking::settings(&e.kind), (2, 4, true));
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
