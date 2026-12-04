//! NeoForge's `send(payload, listener)` and `sendBundled` on a published server over TCP: a tracked
//! send turns `Written` once its frame is on the connection, and a bundled send reaches the wire
//! between two bundle delimiters.
use horizon_protocol::packets::play;
use mod_api::{
    Hooks, IPayloadContext, IPayloadHandler, ModEntry, PayloadBytes, PayloadId, PayloadSendHandle,
    PayloadSendStatus, Registrar,
};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const NAME: &str =
    "game::payload_transport::extension_send_tests::tracked_and_bundled_sends_reach_the_wire";
const CONTROL: &str = "send_probe:control";
const NOTE: &str = "send_probe:note";
const REPORT: &str = "send_probe:report";

static HANDLE: Mutex<Option<PayloadSendHandle>> = Mutex::new(None);

/// Byte 1: send a tracked note. 2: report that send's status. 3: send two notes as a bundle.
struct Control;
impl IPayloadHandler for Control {
    fn handle(
        &self,
        bytes: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), mod_api::PayloadHandleError> {
        let fail = |e: String| mod_api::PayloadHandleError::Failed(e);
        let player = context.player().map_err(|e| fail(format!("{e:?}")))?;
        let note = PayloadId(NOTE.into());
        match bytes.0[0] {
            1 => {
                let host = context.server_host().map_err(|e| fail(format!("{e:?}")))?;
                let handle = player
                    .send_payload_tracked(host, &note, PayloadBytes(vec![9]))
                    .map_err(|e| fail(format!("{e:?}")))?;
                *HANDLE.lock().unwrap() = Some(handle);
            }
            2 => {
                let handle = HANDLE.lock().unwrap().expect("a tracked send");
                let host = context.server_host().map_err(|e| fail(format!("{e:?}")))?;
                let code = match player.payload_send_status(host, handle) {
                    Some(PayloadSendStatus::Pending) => 0,
                    Some(PayloadSendStatus::Written) => 1,
                    Some(PayloadSendStatus::Failed) => 2,
                    None => 3,
                };
                context
                    .reply(&PayloadId(REPORT.into()), PayloadBytes(vec![code]))
                    .map_err(|e| fail(format!("{e:?}")))?;
            }
            4 => {
                let host = context.server_host().map_err(|e| fail(format!("{e:?}")))?;
                player
                    .send_payload(host, &note, PayloadBytes(vec![7]))
                    .map_err(|e| fail(format!("{e:?}")))?;
            }
            5 => {
                // A channel nobody declared is refused by name, and nothing is queued.
                let host = context.server_host().map_err(|e| fail(format!("{e:?}")))?;
                let ghost = PayloadId("send_probe:ghost".into());
                let code = match player.send_payload(host, &ghost, PayloadBytes(vec![7])) {
                    Err(mod_api::PayloadSendError::UnknownPayload(id)) if id == ghost => 1,
                    _ => 0,
                };
                context
                    .reply(&PayloadId(REPORT.into()), PayloadBytes(vec![code]))
                    .map_err(|e| fail(format!("{e:?}")))?;
            }
            _ => {
                let host = context.server_host().map_err(|e| fail(format!("{e:?}")))?;
                let both = vec![
                    (note.clone(), PayloadBytes(vec![1])),
                    (note, PayloadBytes(vec![2])),
                ];
                player
                    .send_payloads_bundled(host, both)
                    .map_err(|e| fail(format!("{e:?}")))?;
            }
        }
        Ok(())
    }
}
struct Registration;
#[mod_api::__subscriptions]
impl Hooks for Registration {
    fn register(&self, registrar: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let mut payloads = registrar.payload_handlers();
        let mut view = payloads.registrar("1");
        view.play_raw(PayloadId(CONTROL.into()), Some(Arc::new(Control)));
        view.play_raw(PayloadId(NOTE.into()), None);
        view.play_raw(PayloadId(REPORT.into()), None);
    }
}

#[derive(Debug, PartialEq)]
enum Seen {
    Delimiter,
    Note(u8),
    Report(u8),
}

/// The next `n` things the probe cares about, answering keep-alives on the way.
fn next(peer: &mut horizon_protocol::connection::Connection, n: usize) -> Vec<Seen> {
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut out = Vec::new();
    while out.len() < n {
        assert!(Instant::now() < deadline, "send probe deadline");
        let (id, body) = peer.recv().unwrap();
        match play::Clientbound::decode(id, &body).unwrap() {
            play::Clientbound::BundleDelimiter(_) => out.push(Seen::Delimiter),
            play::Clientbound::CustomPayload(p) if p.channel == NOTE => {
                out.push(Seen::Note(p.data[0]))
            }
            play::Clientbound::CustomPayload(p) if p.channel == REPORT => {
                out.push(Seen::Report(p.data[0]))
            }
            play::Clientbound::KeepAlive(p) => peer
                .send(&play::Serverbound::KeepAlive(p).encode())
                .unwrap(),
            play::Clientbound::Disconnect(p) => panic!("disconnected: {p:?}"),
            _ => {}
        }
    }
    out
}

#[test]
#[ignore = "daily"]
fn a_plain_send_reaches_the_wire_and_an_undeclared_channel_is_refused_by_name() {
    with_peer(
        "game::payload_transport::extension_send_tests::a_plain_send_reaches_the_wire_and_an_undeclared_channel_is_refused_by_name",
        "HORIZON_PLAIN_SEND_CHILD",
        |peer| {
            super::typed_tests::send(peer, CONTROL, vec![4]);
            assert_eq!(next(peer, 1), [Seen::Note(7)]);
            super::typed_tests::send(peer, CONTROL, vec![5]);
            assert_eq!(next(peer, 1), [Seen::Report(1)]);
        },
    );
}

#[test]
#[ignore = "daily"]
fn tracked_and_bundled_sends_reach_the_wire() {
    with_peer(NAME, "HORIZON_EXTENSION_SEND_CHILD", |peer| {
        // A tracked send: the note arrives, and its handle then reads Written (once, then forgotten).
        super::typed_tests::send(peer, CONTROL, vec![1]);
        assert_eq!(next(peer, 1), [Seen::Note(9)]);
        super::typed_tests::send(peer, CONTROL, vec![2]);
        assert_eq!(next(peer, 1), [Seen::Report(1)]);
        super::typed_tests::send(peer, CONTROL, vec![2]);
        assert_eq!(next(peer, 1), [Seen::Report(3)]);
        // A bundled send: both notes between two delimiters, in order.
        super::typed_tests::send(peer, CONTROL, vec![3]);
        assert_eq!(
            next(peer, 4),
            [
                Seen::Delimiter,
                Seen::Note(1),
                Seen::Note(2),
                Seen::Delimiter
            ]
        );
    });
}

/// A published integrated server with the probe mod and one connected peer, in a fresh process.
fn with_peer(name: &str, flag: &str, script: impl FnOnce(&mut horizon_protocol::connection::Connection)) {
    super::tests::require_resources();
    if super::super::native_entity_refs::tests::run_fresh_cases(name, flag, &["lan"]) {
        return;
    }
    let mods = vec![ModEntry::new("send_probe", Box::new(Registration))].into();
    mod_platform::testing::with_mods(mods, || {
        super::super::native_entity_refs::tests::with_client_game(|game| {
            game.settings.render_distance = 2;
            game.settings.simulation_distance = 2;
            let options = horizon_client::title::WorldOptions {
                world_type: horizon_client::save::WorldPreset::Flat,
                ..Default::default()
            };
            game.open_integrated("extension_send", Some("Send"), Some(1), true, Some(&options))
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(60);
            while !game
                .remote
                .as_ref()
                .is_some_and(|r| r.logged_in && r.joined)
            {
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
            let mut peer = super::sender_tests::connect_peer(port, "SendProbe");
            script(&mut peer);
            drop(peer);
            game.leave_server(None).unwrap();
        });
    });
}
