//! `ToClient::send_to_all` and `ToClient::send_near` (NeoForge's `PlayerList.broadcastAll` and
//! `PlayerList.broadcast`) on a published server with two negotiated TCP guests and the world's
//! owner: each helper sends one host call's payload to exactly the players it selects, and the
//! engine's per-player outcome list names them.
use horizon_protocol::connection::Connection;
use mod_api::{
    Hooks, IPayloadContext, ModEntry, PayloadAccepted, PayloadCodec, PayloadId, PayloadSendError,
    Registrar, ToClient, ToServer,
};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const NAME: &str = "game::payload_transport::group_send_tests::group_sends_reach_exactly_the_selected_players";
const UP: &str = "group_probe:up";
const DOWN: &str = "group_probe:down";
const PEERS: [&str; 2] = ["GroupA", "GroupB"];

#[derive(Debug, PartialEq, PayloadCodec)]
struct Number(i32);

type Outcome = (u128, Result<PayloadAccepted, PayloadSendError>);

static DOWN_TOKEN: Mutex<Option<ToClient<Number>>> = Mutex::new(None);
/// What each trigger's group send answered, by trigger.
static OUTCOMES: Mutex<Vec<(i32, Vec<Outcome>)>> = Mutex::new(Vec::new());
/// What the world owner's own client received.
static OWNER: Mutex<Vec<i32>> = Mutex::new(Vec::new());

fn up(value: Number, context: &mut dyn IPayloadContext) -> Result<(), String> {
    up_inner(&value, context)
}

fn up_inner(value: &Number, context: &mut dyn IPayloadContext) -> Result<(), String> {
    let player = context.player().map_err(|e| format!("{e:?}"))?;
    let host = context.server_host().map_err(|e| format!("{e:?}"))?;
    let level = player.level(host).ok_or("the sender has no level")?;
    let at = player.entity().position(host).ok_or("the sender has no position")?;
    let far = [at[0] + 100_000.0, at[1], at[2]];
    let down = DOWN_TOKEN.lock().unwrap().clone().unwrap();
    let sent = match value.0 {
        1 => down.send_to_all(host, &Number(10)),
        // The sender is excluded; the others stand within the radius.
        2 => down.send_near(host, level, at, 100.0, Some(player), &Number(20)),
        // Nobody stands at the far point, and a negative radius selects nobody.
        3 => down.send_near(host, level, far, 5.0, None, &Number(30)),
        4 => down.send_near(host, level, at, -1.0, None, &Number(40)),
        5 => down.send_to_all(host, &Number(50)),
        other => return Err(format!("unknown trigger {other}")),
    }
    .map_err(|e| format!("{e:?}"))?;
    OUTCOMES
        .lock()
        .unwrap()
        .push((value.0, sent.into_iter().map(|(p, r)| (p.uuid(), r)).collect()));
    Ok(())
}

fn owner(value: Number, _: &mut dyn IPayloadContext) -> Result<(), String> {
    OWNER.lock().unwrap().push(value.0);
    Ok(())
}

struct Registration;
#[mod_api::__subscriptions]
impl Hooks for Registration {
    fn register(&self, registrar: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let mut payloads = registrar.payload_handlers();
        let mut view = payloads.registrar("1");
        let _: ToServer<Number> = view.play_to_server_typed(PayloadId(UP.into()), up);
        *DOWN_TOKEN.lock().unwrap() = Some(view.play_to_client_typed(PayloadId(DOWN.into()), owner));
    }
}

#[test]
#[ignore = "daily"]
fn group_sends_reach_exactly_the_selected_players() {
    super::tests::require_resources();
    if super::super::native_entity_refs::tests::run_fresh_cases(
        NAME,
        "HORIZON_GROUP_SEND_CHILD",
        &["group"],
    ) {
        return;
    }
    let mods = vec![ModEntry::new("group_probe", Box::new(Registration))].into();
    mod_platform::testing::with_mods(mods, || {
        super::super::native_entity_refs::tests::with_client_game(|game| {
            game.settings.render_distance = 2;
            game.settings.simulation_distance = 2;
            let options = horizon_client::title::WorldOptions {
                world_type: horizon_client::save::WorldPreset::Flat,
                ..Default::default()
            };
            game.open_integrated("group_send", Some("Group send"), Some(1), true, Some(&options))
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(60);
            while !game.remote.as_ref().is_some_and(|r| r.logged_in && r.joined) {
                game.poll_remote().unwrap();
                assert!(Instant::now() < deadline, "integrated play not ready");
                std::thread::yield_now();
            }
            let port = game
                .integrated
                .as_ref()
                .unwrap()
                .call(|server| {
                    server.publish(super::super::lan::LanSettings {
                        port: 0,
                        guest_commands: false,
                        force_game_mode: false,
                    })
                })
                .expect("integrated server answered publication request")
                .unwrap();
            let mut peers: Vec<Connection> = PEERS
                .iter()
                .map(|name| super::sender_tests::connect_peer(port, name))
                .collect();
            for trigger in 1..=5u8 {
                super::typed_tests::send(&mut peers[0], UP, vec![0, 0, 0, trigger]);
            }
            // Each guest reads its payloads in the order the server sent them: A (the sender)
            // is left out of the near send, so it never reads 20.
            let a: Vec<_> = [10, 50]
                .map(|_| super::typed_tests::await_reply(&mut peers[0], DOWN))
                .into();
            let b: Vec<_> = [10, 20, 50]
                .map(|_| super::typed_tests::await_reply(&mut peers[1], DOWN))
                .into();
            // `i32` crosses as four big-endian bytes.
            assert_eq!(a, [[0, 0, 0, 10], [0, 0, 0, 50]]);
            assert_eq!(b, [[0, 0, 0, 10], [0, 0, 0, 20], [0, 0, 0, 50]]);
            let deadline = Instant::now() + Duration::from_secs(60);
            while OWNER.lock().unwrap().len() < 3 {
                game.poll_remote().unwrap();
                assert!(Instant::now() < deadline, "the owner's payloads");
                std::thread::yield_now();
            }
            assert_eq!(*OWNER.lock().unwrap(), [10, 20, 50]);
            let outcomes = OUTCOMES.lock().unwrap().clone();
            let uuid = |name: &str| horizon_protocol::crypto::offline_uuid(name);
            let who = |trigger: i32| -> Vec<u128> {
                let (_, sent) = outcomes.iter().find(|(t, _)| *t == trigger).unwrap();
                assert!(sent.iter().all(|(_, r)| *r == Ok(PayloadAccepted::Queued)), "{sent:?}");
                let mut ids: Vec<_> = sent.iter().map(|(p, _)| *p).collect();
                ids.sort_unstable();
                ids
            };
            // Everyone online: the two guests and the world's owner.
            let all = who(1);
            assert_eq!(all.len(), 3);
            assert!(all.contains(&uuid(PEERS[0])) && all.contains(&uuid(PEERS[1])));
            assert_eq!(who(5), all);
            // Near with the sender excluded: the other guest and the owner.
            let near = who(2);
            assert_eq!(near.len(), 2);
            assert!(!near.contains(&uuid(PEERS[0])) && near.contains(&uuid(PEERS[1])));
            assert!(who(3).is_empty(), "nobody stands at the far point");
            assert!(who(4).is_empty(), "a negative radius selects nobody");
            drop(peers);
            game.leave_server(None).unwrap();
        });
    });
}
