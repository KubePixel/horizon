//! `send_tracking_entity` (`IServerChunkCacheExtension.sendToTrackingPlayers`) on a published
//! server over TCP: a payload sent for one player's entity reaches the players tracking it, never
//! the entity's own player and never an online player that does not track it.
use horizon_protocol::packets::{configuration as cfg, play};
use mod_api::{Hooks, IPayloadContext, ModEntry, PayloadId, Registrar, ToClient, VarInt};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

const NAME: &str = "game::payload_transport::send_tracking_tests::a_tracking_send_reaches_the_other_player_and_not_the_entitys_own";
const UP: &str = "track_probe:up";
const NOTE: &str = "track_probe:note";
const REPORT: &str = "track_probe:report";

static TOKENS: Mutex<Option<(ToClient<VarInt>, ToClient<VarInt>)>> = Mutex::new(None);

/// The sender asks: the note goes to everyone tracking the sender's entity, and the sender gets
/// a report of `8 * queued + recipients + (64 if the sender itself was a recipient)`.
fn up(_: VarInt, context: &mut dyn IPayloadContext) -> Result<(), String> {
    let player = context.player().map_err(|e| format!("{e:?}"))?;
    let (note, report) = TOKENS.lock().unwrap().clone().expect("registered");
    let sent = {
        let host = context.server_host().map_err(|e| format!("{e:?}"))?;
        match note.send_tracking_entity(host, player.entity(), &VarInt(5)) {
            Ok(sent) => sent,
            Err(e) => {
                eprintln!("TRACKING ERROR {e:?}");
                return report
                    .reply(context, &VarInt(999))
                    .map(drop)
                    .map_err(|e| format!("{e:?}"));
            }
        }
    };
    let queued = sent.iter().filter(|(_, r)| r.is_ok()).count() as i32;
    let own = sent.iter().any(|(p, _)| *p == player) as i32;
    report
        .reply(context, &VarInt(64 * own + 8 * queued + sent.len() as i32))
        .map(drop)
        .map_err(|e| format!("reply: {e:?}"))
}

/// The notes the integrated player's own client was sent.
static HOST_NOTES: AtomicUsize = AtomicUsize::new(0);

fn client(_: VarInt, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}
fn host_note(_: VarInt, _: &mut dyn IPayloadContext) -> Result<(), String> {
    HOST_NOTES.fetch_add(1, Ordering::SeqCst);
    Ok(())
}

struct Registration;
#[mod_api::__subscriptions]
impl Hooks for Registration {
    fn register(&self, registrar: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let mut payloads = registrar.payload_handlers();
        let mut view = payloads.registrar("1");
        view.play_to_server_typed(PayloadId(UP.into()), up);
        let note = view.play_to_client_typed(PayloadId(NOTE.into()), host_note);
        let report = view.play_to_client_typed(PayloadId(REPORT.into()), client);
        *TOKENS.lock().unwrap() = Some((note, report));
    }
}

/// A connected peer that answers keep-alives and chunk batches as a client does, on a thread of
/// its own, and hands over the probe's payloads it is sent.
struct Peer {
    writer: Arc<Mutex<horizon_protocol::connection::ConnWriter>>,
    events: mpsc::Receiver<(String, Vec<u8>)>,
    /// Everything the peer has been sent so far.
    log: Vec<(String, Vec<u8>)>,
}

impl Peer {
    fn new(conn: horizon_protocol::connection::Connection) -> Self {
        let (mut reader, writer) = conn.split();
        let writer = Arc::new(Mutex::new(writer));
        let (answer, (tx, events)) = (writer.clone(), mpsc::channel());
        std::thread::spawn(move || {
            while let Ok((id, body)) = reader.recv() {
                let reply = match play::Clientbound::decode(id, &body) {
                    Ok(play::Clientbound::CustomPayload(p))
                        if p.channel.starts_with("track_probe:") =>
                    {
                        let _ = tx.send((p.channel, p.data));
                        continue;
                    }
                    Ok(play::Clientbound::KeepAlive(p)) => play::Serverbound::KeepAlive(p),
                    Ok(play::Clientbound::ChunkBatchFinished(_)) => {
                        play::Serverbound::ChunkBatchReceived(play::ChunkBatchReceived {
                            chunks_per_tick: 10.0,
                        })
                    }
                    Ok(play::Clientbound::Disconnect(_)) => return,
                    _ => continue,
                };
                if answer.lock().unwrap().send(&reply.encode()).is_err() {
                    return;
                }
            }
        });
        Self {
            writer,
            events,
            log: Vec::new(),
        }
    }
    fn ask(&self) {
        let up = play::Serverbound::CustomPayload(cfg::CustomPayload {
            channel: UP.into(),
            data: vec![1],
        });
        self.writer.lock().unwrap().send(&up.encode()).unwrap();
    }
    /// The next payload on `channel` within `wait`, everything before it logged.
    fn next_on(&mut self, channel: &str, wait: Duration) -> Option<Vec<u8>> {
        let end = Instant::now() + wait;
        while let Some(left) = end.checked_duration_since(Instant::now()) {
            match self.events.recv_timeout(left) {
                Ok(event) => {
                    self.log.push(event.clone());
                    if event.0 == channel {
                        return Some(event.1);
                    }
                }
                Err(_) => return None,
            }
        }
        None
    }
    fn drain(&mut self) {
        while let Ok(event) = self.events.try_recv() {
            self.log.push(event);
        }
    }
}

#[test]
#[ignore = "daily"]
fn a_tracking_send_reaches_the_other_player_and_not_the_entitys_own() {
    super::tests::require_resources();
    if super::super::native_entity_refs::tests::run_fresh_cases(
        NAME,
        "HORIZON_TRACKING_SEND_CHILD",
        &["lan"],
    ) {
        return;
    }
    let mods = vec![ModEntry::new("track_probe", Box::new(Registration))].into();
    mod_platform::testing::with_mods(mods, || {
        super::super::native_entity_refs::tests::with_client_game(|game| {
            game.settings.render_distance = 2;
            game.settings.simulation_distance = 2;
            let options = horizon_client::title::WorldOptions {
                world_type: horizon_client::save::WorldPreset::Flat,
                ..Default::default()
            };
            game.open_integrated("tracking", Some("Tracking"), Some(1), true, Some(&options))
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
            let mut sender = Peer::new(super::sender_tests::connect_peer(port, "TrackSender"));
            // Asks until the report is `want` (tracking follows the server's ticks).
            let ask = |game: &mut super::Game<'_>, sender: &mut Peer, want: u8| {
                let deadline = Instant::now() + Duration::from_secs(60);
                loop {
                    sender.ask();
                    let report = sender.next_on(REPORT, Duration::from_secs(10));
                    if report.as_deref() == Some(&[want][..]) {
                        return;
                    }
                    assert!(
                        Instant::now() < deadline,
                        "wanted report {want}: {report:?}"
                    );
                    for _ in 0..20 {
                        game.poll_remote().unwrap();
                        std::thread::sleep(Duration::from_millis(10));
                    }
                }
            };
            // The integrated player tracks the sender: one recipient, queued, and not the sender.
            ask(game, &mut sender, 9);
            // Another player is online but does not track the sender: still one recipient.
            let mut other = Peer::new(super::sender_tests::connect_peer(port, "TrackOther"));
            ask(game, &mut sender, 9);
            // The tracker's client was sent the note; the sender and the non-tracker were not.
            let deadline = Instant::now() + Duration::from_secs(30);
            while HOST_NOTES.load(Ordering::SeqCst) == 0 {
                game.poll_remote().unwrap();
                assert!(
                    Instant::now() < deadline,
                    "the tracking player was never sent the note"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
            assert_eq!(other.next_on(NOTE, Duration::from_secs(2)), None);
            other.drain();
            assert!(other.log.is_empty(), "{:?}", other.log);
            sender.drain();
            assert!(
                sender.log.iter().all(|(channel, _)| channel == REPORT),
                "{:?}",
                sender.log
            );
            drop((sender, other));
            game.leave_server(None).unwrap();
        });
    });
}
