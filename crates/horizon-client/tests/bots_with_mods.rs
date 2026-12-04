//! `horizon-bots` against a server that runs a `side = "both"` mod: with `--accept-server-mods` a bot passes
//! the mod-list and content-identity checks, stays connected and goes where `--goto` says; without it the same
//! server still refuses it (the checks are not weakened). Loopback only; no prepared resources.
extern crate horizon_client_lib as horizon_client;
use horizon_client::{
    chunk::MIN_Y,
    lan::{
        Lan, NetConfig,
        chunks::ChunkEncoder,
        data::SyncData,
        hub::{HostEvent, Hub, HubConfig, TickCtx},
    },
    world::World,
};
use horizon_protocol::mod_list::{self, Entry, Side};
use horizon_world::{
    native_load_context::{DataLoadOrigin, LoadContext, LoadInputs, LoopSide},
    registry::BlockStateId,
};
use std::{
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

const SPAWN: [f64; 3] = [8.5, MIN_Y as f64 + 5.0, 8.5];

/// A host whose mod list and content identity a mod-less client cannot match.
struct Host {
    hub: Hub,
    world: World,
    next_entity: u32,
}

impl Host {
    fn start() -> Self {
        // One process-wide list; every test here sets the same one.
        let _ = mod_list::set_local(vec![Entry {
            id: "both_mod".into(),
            version: "1.0".into(),
            side: Side::Both,
        }]);
        let mut sync = SyncData::empty();
        sync.content_identity = Some([7; 32]);
        let sync = Arc::new(sync);
        let net = NetConfig {
            announce: false,
            ..NetConfig::loopback(0, "Bots with mods".into(), 8)
        };
        let lan = Lan::start_with(sync.clone(), net).unwrap();
        let encoder = ChunkEncoder::new(
            [] as [(Arc<str>, bool); 0],
            &horizon_protocol::registry::Builtin::default(),
            &[],
            &[],
        );
        let config = HubConfig {
            allow_flight: true,
            default_game_mode: 1,
            guest_commands: false,
            force_game_mode: false,
            hardcore: false,
            view_distance: 3,
            simulation_distance: 3,
            integrated: true,
            dimension: "minecraft:overworld".into(),
            seed: 1,
            max_players: 8,
            levels: Default::default(),
            level_seeds: Default::default(),
        };
        let load = Arc::new(
            LoadContext::new(
                DataLoadOrigin::ServerDataLoad,
                Arc::new(LoadInputs::new(Default::default(), Default::default())),
                [],
            )
            .loop_context(LoopSide::Server, []),
        );
        Self {
            hub: Hub::new(lan, sync, encoder, config, load),
            world: World::new(BlockStateId(0), 0),
            next_entity: 100,
        }
    }

    fn tick(&mut self) {
        let mut ctx = TickCtx {
            sea_level: 63,
            world: &mut self.world,
            entities: &[],
            next_entity: &mut self.next_entity,
            spawn: SPAWN,
            spawn_angle: [0.0; 2],
            spawn_dimension: "minecraft:overworld",
            difficulty: 2,
            difficulty_locked: false,
            clock_rate: 1.0,
            tick_rate: 20.0,
            tick_frozen: false,
            tick_steps: Default::default(),
            collision: None,
            border: &horizon_client::worldborder::WorldBorder::default(),
            streaming: None,
        };
        for event in self.hub.tick(&mut ctx) {
            if let HostEvent::Joined(conn) = event {
                self.hub.place_new_player(conn, &mut ctx);
            }
        }
    }

    /// Ticks until the bots' run ends; the report it wrote.
    fn run_bots(&mut self, tag: &str, extra: &[&str]) -> serde_json::Value {
        let report =
            std::env::temp_dir().join(format!("bots-with-mods-{}-{tag}.json", std::process::id()));
        let mut args: Vec<String> = [
            "--server",
            &format!("127.0.0.1:{}", self.hub.lan.port),
            "--bots",
            "1",
            "--seconds",
            "6",
            "--join-every",
            "0",
            "--report",
            report.to_str().unwrap(),
        ]
        .map(String::from)
        .into();
        args.extend(extra.iter().map(|a| a.to_string()));
        let bots = thread::spawn(move || horizon_bots::run(args));
        let start = Instant::now();
        while !bots.is_finished() {
            self.tick();
            thread::sleep(Duration::from_millis(10));
            assert!(start.elapsed() < Duration::from_secs(60), "timed out");
        }
        bots.join().unwrap();
        let text = std::fs::read_to_string(&report).unwrap();
        std::fs::remove_file(&report).ok();
        serde_json::from_str(&text).unwrap()
    }
}

#[test]
fn a_bot_that_accepts_the_servers_mods_joins_stays_and_goes_where_told() {
    let mut host = Host::start();
    let to = [SPAWN[0] + 3.0, SPAWN[1] + 2.0, SPAWN[2] - 1.0];
    let at = to.map(|v| v.to_string()).join(",");
    let report = host.run_bots(
        "goto",
        &["--accept-server-mods", "--behaviour", "goto", "--goto", &at],
    );
    let bot = &report["per_bot"][0];
    assert_eq!(report["joined"], 1, "{report}");
    assert!(bot["error"].is_null(), "{report}");
    assert_eq!(host.hub.guests.len(), 1, "the bot stayed connected");
    let last = host.hub.guests[0].position;
    assert!(
        (0..3).all(|i| (last[i] - to[i]).abs() < 1e-6),
        "bot at {last:?}, wanted {to:?}"
    );
}

#[test]
fn a_bot_without_the_flag_is_still_refused_by_the_same_server() {
    let mut host = Host::start();
    let report = host.run_bots("refused", &["--brand", "horizon", "--behaviour", "stand"]);
    assert_eq!(report["joined"], 0, "{report}");
    let error = report["per_bot"][0]["error"].as_str().unwrap_or_default();
    assert!(error.contains("both_mod"), "{error}");
}
