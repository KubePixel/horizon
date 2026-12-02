use mod_api::{
    HandlerThread, Hooks, IPayloadContext, IPayloadHandler, ModEntry, PayloadBytes,
    PayloadContextError, PayloadDirection, PayloadId, PayloadProtocol, PayloadWork,
    PayloadWorkStatus, Registrar,
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::time::{Duration, Instant};

const NAME: &str = "game::payload_transport::config_tests::tcp_configuration_reply_precedes_finish";
static NETWORK_ENTERED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

const CHANNEL: &str = "raw_probe:message";
struct Probe {
    expected: Arc<Vec<u8>>,
    server: Arc<AtomicUsize>,
    client: Arc<AtomicUsize>,
    network: bool,
}
struct Handler {
    expected: Arc<Vec<u8>>,
    hits: Arc<AtomicUsize>,
    server: bool,
    network: bool,
}
struct Work {
    bytes: std::sync::Mutex<Option<PayloadBytes>>,
    hits: Arc<AtomicUsize>,
    server: bool,
    network_thread: std::thread::ThreadId,
}
impl PayloadWork for Work {
    fn run(&self, context: &mut dyn IPayloadContext) -> Result<(), String> {
        assert_ne!(
            std::thread::current().id(),
            self.network_thread,
            "work must actually switch executors"
        );
        assert_eq!(context.protocol(), PayloadProtocol::Configuration);
        assert!(matches!(
            context.player(),
            Err(PayloadContextError::NoPlayer)
        ));
        finish(
            self.bytes.lock().unwrap().take().unwrap(),
            context,
            self.server,
            &self.hits,
        )
    }
}
fn finish(
    bytes: PayloadBytes,
    context: &mut dyn IPayloadContext,
    server: bool,
    hits: &AtomicUsize,
) -> Result<(), String> {
    if server {
        assert_eq!(std::thread::current().name(), Some("Server thread"));
        assert_eq!(context.flow(), PayloadDirection::ToServer);
        assert!(context.server_host().is_ok());
        assert!(matches!(
            context.client_host(),
            Err(PayloadContextError::WrongSide)
        ));
        context
            .reply(&PayloadId(CHANNEL.into()), bytes)
            .map_err(|error| format!("reply: {error:?}"))?;
    } else {
        assert_eq!(context.flow(), PayloadDirection::ToClient);
        assert!(context.client_host().is_ok());
        assert!(matches!(
            context.server_host(),
            Err(PayloadContextError::WrongSide)
        ));
    }
    hits.fetch_add(1, Ordering::SeqCst);
    Ok(())
}
impl IPayloadHandler for Handler {
    fn handle(
        &self,
        bytes: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), mod_api::PayloadHandleError> {
        assert_eq!(
            &bytes.0,
            self.expected.as_ref(),
            "exact raw application bytes"
        );
        assert_eq!(context.protocol(), PayloadProtocol::Configuration);
        assert!(matches!(
            context.player(),
            Err(PayloadContextError::NoPlayer)
        ));
        if self.network {
            NETWORK_ENTERED.store(true, Ordering::SeqCst);
            if self.server {
                assert!(matches!(
                    context.server_host(),
                    Err(PayloadContextError::WrongThread)
                ));
                assert!(matches!(
                    context.client_host(),
                    Err(PayloadContextError::WrongSide)
                ));
            } else {
                assert!(matches!(
                    context.client_host(),
                    Err(PayloadContextError::WrongThread)
                ));
                assert!(matches!(
                    context.server_host(),
                    Err(PayloadContextError::WrongSide)
                ));
            }
            assert_eq!(
                context.enqueue_work(Arc::new(Work {
                    bytes: std::sync::Mutex::new(Some(bytes)),
                    hits: self.hits.clone(),
                    server: self.server,
                    network_thread: std::thread::current().id(),
                })),
                Ok(PayloadWorkStatus::Queued)
            );
            Ok(())
        } else {
            finish(bytes, context, self.server, &self.hits)
                .map_err(mod_api::PayloadHandleError::Failed)
        }
    }
}
#[mod_api::__subscriptions]
impl Hooks for Probe {
    fn register(&self, registrar: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        registrar
            .payload_handlers()
            .registrar("1")
            .executes_on(if self.network {
                HandlerThread::Network
            } else {
                HandlerThread::Main
            })
            .configuration_bidirectional(
                PayloadId(CHANNEL.into()),
                Arc::new(Handler {
                    expected: self.expected.clone(),
                    hits: self.server.clone(),
                    server: true,
                    network: self.network,
                }),
                Some(Arc::new(Handler {
                    expected: self.expected.clone(),
                    hits: self.client.clone(),
                    server: false,
                    network: self.network,
                })),
            );
    }
}

// A controlled peer holds known packs while the real server executor replies.
#[test]
#[ignore = "daily"]
fn tcp_configuration_reply_precedes_finish() {
    super::tests::require_resources();
    if super::super::native_entity_refs::tests::run_fresh_cases(
        NAME,
        "HORIZON_CONFIG_TRANSPORT_CHILD",
        &["main", "network"],
    ) {
        return;
    }
    let network = std::env::var("HORIZON_CONFIG_TRANSPORT_CHILD").unwrap() == "network";
    let expected = Arc::new(
        (0..1 << 20)
            .map(|i| ((i * 31 + 7) % 251) as u8)
            .collect::<Vec<_>>(),
    );
    let hits = Arc::new(AtomicUsize::new(0));
    let mods = vec![ModEntry::new(
        "raw_probe",
        Box::new(Probe {
            expected: expected.clone(),
            server: hits.clone(),
            client: Arc::new(AtomicUsize::new(0)),
            network,
        }),
    )]
    .into();
    mod_platform::testing::with_mods(mods, || {
        super::super::native_entity_refs::tests::with_client_game(|game| {
            game.settings.render_distance = 2;
            game.settings.simulation_distance = 2;
            let options = horizon_client::title::WorldOptions {
                world_type: horizon_client::save::WorldPreset::Flat,
                ..Default::default()
            };
            game.open_integrated(
                "config_transport",
                Some("Configuration transport"),
                Some(1),
                true,
                Some(&options),
            )
            .unwrap();
            let deadline = Instant::now() + Duration::from_secs(60);
            while !game
                .remote
                .as_ref()
                .is_some_and(|r| r.logged_in && r.joined)
            {
                game.poll_remote().unwrap();
                assert!(Instant::now() < deadline);
                std::thread::yield_now();
            }
            // Publication belongs to the serving Game, not the window's client Game.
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
            controlled_peer(port, &expected, game, network);
            assert_eq!(hits.load(Ordering::SeqCst), 1);
            game.leave_server(None).unwrap();
        });
    });
}

/// Real login and payload negotiation, stopped at the known-packs configuration barrier.
pub(super) fn configuration_peer(
    port: u16,
) -> (
    horizon_protocol::connection::Connection,
    Arc<horizon_client::raw_payloads::Local>,
    horizon_protocol::packets::configuration::SelectKnownPacks,
) {
    use horizon_protocol::{
        connection::Connection,
        packets::{Empty, configuration as cfg, handshake, login},
        payload_negotiation::Control,
    };
    let mut c = Connection::connect("127.0.0.1", port, Duration::from_secs(10)).unwrap();
    c.reader
        .set_read_timeout(Some(Duration::from_secs(30)))
        .unwrap();
    c.send(
        &handshake::Serverbound::Intention(handshake::Intention {
            protocol: horizon_protocol::PROTOCOL_VERSION,
            host: "127.0.0.1".into(),
            port,
            intent: handshake::LOGIN,
        })
        .encode(),
    )
    .unwrap();
    c.send(
        &login::Serverbound::Hello(login::ServerHello {
            name: "ConfigPeer".into(),
            uuid: horizon_protocol::crypto::offline_uuid("ConfigPeer"),
        })
        .encode(),
    )
    .unwrap();
    loop {
        let (id, body) = c.recv().unwrap();
        match login::Clientbound::decode(id, &body).unwrap() {
            login::Clientbound::Compression(p) => c.set_compression(p.threshold),
            login::Clientbound::LoginFinished(_) => break,
            p => panic!("unexpected login packet {p:?}"),
        }
    }
    c.send(&login::Serverbound::LoginAcknowledged(Empty).encode())
        .unwrap();
    let local =
        horizon_client::raw_payloads::Local::capture(horizon_client::raw_payloads::Side::Client)
            .unwrap();
    c.send(
        &cfg::Serverbound::CustomPayload(cfg::CustomPayload {
            channel: horizon_protocol::payload_negotiation::CHANNEL.into(),
            data: Control::Query.encode().unwrap(),
        })
        .encode(),
    )
    .unwrap();
    let mut known = None;
    let mut offered = false;
    let mut queried = false;
    while known.is_none() || !offered {
        let (id, body) = c.recv().unwrap();
        match cfg::Clientbound::decode(id, &body).unwrap() {
            cfg::Clientbound::SelectKnownPacks(p) => known = Some(p),
            cfg::Clientbound::CustomPayload(p)
                if p.channel == horizon_protocol::payload_negotiation::CHANNEL =>
            {
                match Control::decode(&p.data).unwrap() {
                    Control::Query => {
                        assert!(!queried, "duplicate query");
                        assert!(!offered, "query after offer");
                        queried = true;
                        c.send(
                            &cfg::Serverbound::CustomPayload(cfg::CustomPayload {
                                channel: horizon_protocol::payload_negotiation::CHANNEL.into(),
                                data: Control::Offer(local.manifest.clone()).encode().unwrap(),
                            })
                            .encode(),
                        )
                        .unwrap();
                    }
                    Control::Offer(_) => {
                        assert!(queried, "offer before initial server query");
                        assert!(!offered, "duplicate offer");
                        offered = true;
                    }
                }
            }
            cfg::Clientbound::FinishConfiguration(_) => panic!("finished before known packs"),
            cfg::Clientbound::Disconnect(p) => panic!("disconnected: {p:?}"),
            _ => {}
        }
    }
    (c, local, known.unwrap())
}

fn controlled_peer(port: u16, expected: &[u8], game: &super::super::Game<'_>, network: bool) {
    use horizon_protocol::packets::{Empty, configuration as cfg, play};
    let (mut c, local, known) = configuration_peer(port);
    struct Release(std::sync::mpsc::Sender<()>);
    impl Drop for Release {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }
    let (release, held) = std::sync::mpsc::channel();
    // Also release main during assertion unwinding, before the fixture shuts down.
    let release = Release(release);
    if network {
        let (entered, ready) = std::sync::mpsc::channel();
        assert!(game.integrated.as_ref().unwrap().post(move |_| {
            entered.send(()).unwrap();
            held.recv_timeout(Duration::from_secs(30)).unwrap();
        }));
        ready.recv_timeout(Duration::from_secs(30)).unwrap();
    }
    c.send(
        &cfg::Serverbound::CustomPayload(cfg::CustomPayload {
            channel: CHANNEL.into(),
            data: expected.to_vec(),
        })
        .try_encode_with_payload_codecs(&local.codecs)
        .unwrap(),
    )
    .unwrap();
    if network {
        let deadline = Instant::now() + Duration::from_secs(30);
        while !NETWORK_ENTERED.load(Ordering::SeqCst) {
            assert!(
                Instant::now() < deadline,
                "NETWORK handler never ran while main was held"
            );
            std::thread::yield_now();
        }
    }
    // Known packs releases registry construction, but main is still deliberately held.
    c.send(&cfg::Serverbound::SelectKnownPacks(known).encode())
        .unwrap();
    if network {
        loop {
            let (id, body) = c.recv().unwrap();
            match cfg::Clientbound::decode(id, &body).unwrap() {
                cfg::Clientbound::UpdateTags(_) => break,
                cfg::Clientbound::FinishConfiguration(_) => {
                    panic!("finish overtook blocked main work")
                }
                cfg::Clientbound::CustomPayload(p) => {
                    assert_ne!(p.channel, CHANNEL, "reply before main work ran")
                }
                cfg::Clientbound::Disconnect(p) => panic!("disconnected: {p:?}"),
                _ => {}
            }
        }
        // ConnReader::fill_from commits each successful read to its persistent buffer;
        // fill maps WouldBlock/TimedOut without discarding any partial frame. A later
        // recv therefore resumes safely even if this probe timed out mid-frame.
        c.reader
            .set_read_timeout(Some(Duration::from_millis(250)))
            .unwrap();
        let probe = c.recv();
        c.reader
            .set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
        assert!(
            probe.as_ref().is_err_and(|error| error.is_timed_out()),
            "packet escaped the main-work fence: {probe:?}"
        );
    }
    drop(release);
    let mut replies = 0;
    loop {
        let (id, body) = c.recv().unwrap();
        // Inspect the socket bytes BEFORE any registered CustomPayload decoder.
        if id == horizon_protocol::ids::configuration::clientbound::CUSTOM_PAYLOAD {
            use horizon_protocol::buf::{Codec, Ident, Reader};
            let mut reader = Reader::new(&body);
            if Ident::read(&mut reader).unwrap() == CHANNEL {
                assert!(
                    reader.rest() == expected,
                    "TCP configuration body must be exact application bytes, without an inner envelope"
                );
            }
        }
        match cfg::Clientbound::decode(id, &body).unwrap() {
            cfg::Clientbound::CustomPayload(p) if p.channel == CHANNEL => {
                assert_eq!(p.data, expected);
                replies += 1;
                assert_eq!(replies, 1);
            }
            cfg::Clientbound::CustomPayload(p) => assert_ne!(p.channel, "horizon:mod_net"),
            cfg::Clientbound::FinishConfiguration(_) => {
                assert_eq!(replies, 1);
                break;
            }
            cfg::Clientbound::Disconnect(p) => panic!("disconnected: {p:?}"),
            _ => {}
        }
    }
    c.send(&cfg::Serverbound::FinishConfiguration(Empty).encode())
        .unwrap();
    // Receiving the play login proves the actual connection handed off successfully.
    loop {
        let (id, body) = c.recv().unwrap();
        match play::Clientbound::decode(id, &body).unwrap() {
            play::Clientbound::Login(_) => break,
            play::Clientbound::CustomPayload(p) => {
                assert_ne!(p.channel, CHANNEL, "configuration reply leaked into play")
            }
            _ => {}
        }
    }
}

// A mod configuration task (`Registrar::register_configuration_task`): it sends its payload to
// the joining client and holds configuration until the client's answer finishes it.
const TASK: &str = "task_probe:greet";
const HELLO: &str = "task_probe:hello";
const ANSWER: &str = "task_probe:answer";
struct Greet;
impl mod_api::IConfigurationTask for Greet {
    fn start(&self, task: &mut dyn mod_api::ConfigurationTaskContext) -> Result<(), String> {
        let hello = PayloadId(HELLO.into());
        if !task.client_has(&hello) {
            task.finish();
            return Ok(());
        }
        task.send(&hello, PayloadBytes(b"welcome".to_vec()))
            .map_err(|error| format!("{error:?}"))
    }
}
struct Answer;
impl IPayloadHandler for Answer {
    fn handle(
        &self,
        _: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), mod_api::PayloadHandleError> {
        assert_eq!(
            context.finish_configuration_task("task_probe:other"),
            Err(PayloadContextError::NoTask)
        );
        context
            .finish_configuration_task(TASK)
            .map_err(|error| mod_api::PayloadHandleError::Failed(format!("{error:?}")))
    }
}
/// The client's half: it answers the task's payload.
struct Reply;
impl IPayloadHandler for Reply {
    fn handle(
        &self,
        _: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), mod_api::PayloadHandleError> {
        context
            .reply(&PayloadId(ANSWER.into()), PayloadBytes(b"ok".to_vec()))
            .map(drop)
            .map_err(|error| mod_api::PayloadHandleError::Failed(format!("{error:?}")))
    }
}
struct TaskProbe;
#[mod_api::__subscriptions]
impl Hooks for TaskProbe {
    fn register(&self, registrar: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        registrar
            .payload_handlers()
            .registrar("1")
            .executes_on(HandlerThread::Network)
            .configuration_to_client(PayloadId(HELLO.into()), Some(Arc::new(Reply)))
            .configuration_to_server(PayloadId(ANSWER.into()), Arc::new(Answer));
        registrar
            .register_configuration_task("greet", Arc::new(Greet))
            .unwrap();
    }
}

#[test]
#[ignore = "daily"]
fn a_configuration_task_holds_the_client_until_it_answers() {
    super::tests::require_resources();
    crate::game::in_own_process(
        "game::payload_transport::config_tests::a_configuration_task_holds_the_client_until_it_answers",
        configuration_task_case,
    );
}

fn configuration_task_case() {
    let mods: mod_api::Mods = vec![ModEntry::new("task_probe", Box::new(TaskProbe))].into();
    run_configuration_task("task_probe", mods);
}

/// The compiled guest's configuration task, as the native one: the fixture registers it beside
/// this observer, under its own namespace.
#[test]
#[ignore = "needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD"]
fn a_compiled_guests_configuration_task_holds_the_client_until_it_answers() {
    super::tests::require_resources();
    crate::game::in_own_process(
        "game::payload_transport::config_tests::a_compiled_guests_configuration_task_holds_the_client_until_it_answers",
        || {
            horizon_guest_stack::run_on_guest_stack(|| {
                const OBSERVER: &str = "wasm_config_task_observer";
                struct Observer;
                #[mod_api::__subscriptions]
                impl Hooks for Observer {}
                let mut mods =
                    super::super::block_entity_tick_reply_tests::wasm_mods_with(&[OBSERVER]);
                mods.push(ModEntry::new(OBSERVER, Box::new(Observer)));
                run_configuration_task("wasm_fixture", mods.into());
            })
        },
    );
}

/// A configuration task of `mods`, whose task and payloads are `<namespace>:greet`, `:hello` and
/// `:answer`, holds a joining client until it answers.
fn run_configuration_task(namespace: &str, mods: mod_api::Mods) {
    use horizon_protocol::packets::configuration as cfg;
    let hello_channel = format!("{namespace}:hello");
    let answer_channel = format!("{namespace}:answer");
    let (hello, answer) = (hello_channel.as_str(), answer_channel.as_str());
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        super::super::native_entity_refs::tests::with_client_game(|game| {
            game.settings.render_distance = 2;
            game.settings.simulation_distance = 2;
            let options = horizon_client::title::WorldOptions {
                world_type: horizon_client::save::WorldPreset::Flat,
                ..Default::default()
            };
            game.open_integrated(
                &format!("config_task_{namespace}"),
                Some("Configuration task"),
                Some(1),
                true,
                Some(&options),
            )
            .unwrap();
            let deadline = Instant::now() + Duration::from_secs(60);
            while !game
                .remote
                .as_ref()
                .is_some_and(|r| r.logged_in && r.joined)
            {
                game.poll_remote().unwrap();
                assert!(Instant::now() < deadline);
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
            let (mut c, local, known) = configuration_peer(port);
            c.send(&cfg::Serverbound::SelectKnownPacks(known).encode())
                .unwrap();
            // The task's payload comes before the end of configuration.
            loop {
                let (id, body) = c.recv().unwrap();
                match cfg::Clientbound::decode_with_payload_codecs(id, &body, &local.codecs)
                    .unwrap()
                {
                    cfg::Clientbound::CustomPayload(p) if p.channel == hello => {
                        assert_eq!(p.data, b"welcome");
                        break;
                    }
                    cfg::Clientbound::FinishConfiguration(_) => {
                        panic!("finished before the task ran")
                    }
                    cfg::Clientbound::Disconnect(p) => panic!("disconnected: {p:?}"),
                    _ => {}
                }
            }
            // It holds the client: no finish until the answer.
            c.reader
                .set_read_timeout(Some(Duration::from_millis(500)))
                .unwrap();
            loop {
                match c.recv() {
                    Err(error) if error.is_timed_out() => break,
                    Ok((id, body)) => {
                        let packet =
                            cfg::Clientbound::decode_with_payload_codecs(id, &body, &local.codecs)
                                .unwrap();
                        assert!(
                            !matches!(packet, cfg::Clientbound::FinishConfiguration(_)),
                            "finished early"
                        );
                    }
                    Err(error) => panic!("{error}"),
                }
            }
            c.reader
                .set_read_timeout(Some(Duration::from_secs(30)))
                .unwrap();
            c.send(
                &cfg::Serverbound::CustomPayload(cfg::CustomPayload {
                    channel: answer.into(),
                    data: b"ok".to_vec(),
                })
                .try_encode_with_payload_codecs(&local.codecs)
                .unwrap(),
            )
            .unwrap();
            loop {
                let (id, body) = c.recv().unwrap();
                match cfg::Clientbound::decode_with_payload_codecs(id, &body, &local.codecs)
                    .unwrap()
                {
                    cfg::Clientbound::FinishConfiguration(_) => break,
                    cfg::Clientbound::Disconnect(p) => panic!("disconnected: {p:?}"),
                    _ => {}
                }
            }
            game.leave_server(None).unwrap();
        });
    });
}
