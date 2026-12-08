#![cfg(test)]
//! Client hooks Fabric parity added (KubePixel/kuberizon#6), through a loopback client:
//! `client_entity_join` once an `AddEntity` is set up, an ID added again leaving first,
//! `client_entity_leave` for the IDs a `RemoveEntities` names that the client held and for every
//! entity left when the client level goes; `client_title_received` replacing a title and
//! cancelling a subtitle, which `client_message_canceled` tells, and `client_titles_cleared` after a clear.
use crate::game::Game;
use crate::game::execution_role::ExecutionRole;
use crate::game::native_entity_refs::tests::{run_fresh_cases, with_game_role};
use horizon_core::nbt::Tag;
use horizon_protocol::packets::play::{self, Clientbound as C, SpawnInfo};
use mod_api::{ClientEntityJoinEvent, ClientEntityLeaveEvent, ClientHost, Hooks};
use std::sync::Mutex;

/// Each event: its name, dimension, entity ID (a clear's reset flag) and kind.
type Call = (&'static str, String, u32, String);
static CALLS: Mutex<Vec<Call>> = Mutex::new(Vec::new());

struct Probe;
#[mod_api::__subscriptions]
impl Hooks for Probe {
    fn client_entity_join(&self, _: &mut dyn ClientHost, e: &mut ClientEntityJoinEvent<'_>) {
        let call = ("join", e.dimension.into(), e.entity, e.kind.into());
        CALLS.lock().unwrap().push(call);
    }
    fn client_entity_leave(&self, _: &mut dyn ClientHost, e: &mut ClientEntityLeaveEvent<'_>) {
        let call = ("leave", e.dimension.into(), e.entity, e.kind.into());
        CALLS.lock().unwrap().push(call);
    }
    fn client_title_received(
        &self,
        _: &mut dyn ClientHost,
        e: &mut mod_api::ClientTitleReceivedEvent<'_>,
    ) -> mod_api::Flow {
        if e.subtitle {
            return mod_api::Flow::Cancel;
        }
        *e.message = mod_api::Text::literal("changed");
        mod_api::Flow::Continue
    }
    fn client_message_canceled(
        &self,
        _: &mut dyn ClientHost,
        e: &mut mod_api::ClientMessageCanceledEvent<'_>,
    ) {
        let sub = u32::from(*e.message == mod_api::Text::literal("sub"));
        let call = ("canceled", format!("{:?}", e.kind), sub, String::new());
        CALLS.lock().unwrap().push(call);
    }
    fn client_titles_cleared(
        &self,
        _: &mut dyn ClientHost,
        e: &mut mod_api::ClientTitlesClearedEvent,
    ) {
        let call = ("cleared", String::new(), u32::from(e.reset), String::new());
        CALLS.lock().unwrap().push(call);
    }
}

fn take_calls() -> Vec<Call> {
    std::mem::take(&mut *CALLS.lock().unwrap())
}

fn call(name: &'static str, entity: u32, kind: &str) -> Call {
    let kind = format!("minecraft:{kind}");
    (name, "minecraft:overworld".into(), entity, kind)
}

fn overworld() -> SpawnInfo {
    SpawnInfo {
        dimension_type: 0,
        dimension: "minecraft:overworld".into(),
        seed: 0,
        game_type: 1,
        previous_game_type: None,
        debug: false,
        flat: true,
        last_death: None,
        portal_cooldown: 0,
        sea_level: 63,
    }
}

fn with_client(f: impl FnOnce(&mut Game<'_>)) {
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("fabric_probe", Box::new(Probe))].into();
    mod_platform::testing::with_mods(mods, || {
        let base = std::path::PathBuf::from(std::env::var_os("HORIZON_TEST_RESOURCES").unwrap());
        let root = crate::game::mods::content_root(&base, &Default::default()).unwrap();
        let root = root.prepared().to_path_buf();
        with_game_role(root, ExecutionRole::Client, |game| {
            game.native_lifecycle = crate::game::native_lifecycle::NativeLifecycle::default();
            let (client, _server) = horizon_protocol::connection::Pipe::pair();
            game.connect_local(client, "FabricProbe").unwrap();
            let reason = horizon_client::level_loading::Reason::Other;
            game.enter_remote_dimension(&overworld(), false, reason);
            game.remote.as_mut().unwrap().logged_in = true;
            take_calls();
            f(game);
        });
    });
}

fn add(game: &mut Game<'_>, id: i32, kind: &str) {
    let registry = game
        .remote
        .as_ref()
        .unwrap()
        .builtin
        .get("minecraft:entity_type");
    let kind = registry.unwrap().id(&format!("minecraft:{kind}")).unwrap();
    game.handle_packet(C::AddEntity(play::AddEntity {
        id,
        uuid: id as u128,
        kind,
        position: [10.0, 64.0, 12.0],
        velocity: [0.0; 3],
        pitch: 0,
        yaw: 0,
        head_yaw: 0,
        data: 0,
    }))
    .unwrap();
}

/// Joins once set up, a re-added ID leaves first, a removal tells only held IDs, and a
/// dimension change tells the entities left as the old dimension's.
#[test]
#[ignore = "daily"]
fn a_client_tells_entities_joining_and_leaving_its_level() {
    const NAME: &str = "game::native_hooks::client_entity_hooks_tests::a_client_tells_entities_joining_and_leaving_its_level";
    if run_fresh_cases(NAME, "HORIZON_CLIENT_ENTITY_HOOKS", &["game"]) {
        return;
    }
    with_client(|game| {
        add(game, 5, "pig");
        assert_eq!(take_calls(), [call("join", 5, "pig")]);
        assert!(
            game.tracks_remote_entity(5),
            "the entity is in the level when told"
        );

        add(game, 5, "zombie");
        assert_eq!(
            take_calls(),
            [call("leave", 5, "pig"), call("join", 5, "zombie")]
        );

        let gone = play::RemoveEntities { ids: vec![5, 99] };
        game.handle_packet(C::RemoveEntities(gone)).unwrap();
        assert_eq!(
            take_calls(),
            [call("leave", 5, "zombie")],
            "an ID never added is not told"
        );

        add(game, 7, "cow");
        add(game, 6, "sheep");
        take_calls();
        let nether = SpawnInfo {
            dimension: "minecraft:the_nether".into(),
            ..overworld()
        };
        game.enter_remote_dimension(&nether, false, horizon_client::level_loading::Reason::Other);
        assert_eq!(
            take_calls(),
            [call("leave", 6, "sheep"), call("leave", 7, "cow")]
        );
    });
}

/// A listener replaces the title and cancels the subtitle, which every mod is told of; a clear is
/// told with its reset flag.
#[test]
#[ignore = "daily"]
fn a_client_tells_titles_and_their_clear() {
    const NAME: &str =
        "game::native_hooks::client_entity_hooks_tests::a_client_tells_titles_and_their_clear";
    if run_fresh_cases(NAME, "HORIZON_CLIENT_TITLE_HOOKS", &["game"]) {
        return;
    }
    with_client(|game| {
        let text = |s: &str| play::Text {
            text: Tag::String(s.into()),
        };
        game.handle_packet(C::SetTitleText(text("big"))).unwrap();
        let title = game.titles.title.as_ref().map(|t| t.plain());
        assert_eq!(title.as_deref(), Some("changed"));
        game.handle_packet(C::SetSubtitleText(text("sub"))).unwrap();
        assert!(
            game.titles.subtitle.is_none(),
            "a cancelled subtitle is not set"
        );
        game.handle_packet(C::ClearTitles(play::Bool1 { value: true }))
            .unwrap();
        assert!(game.titles.title.is_none());
        let canceled = ("canceled", "Subtitle".to_owned(), 1, String::new());
        let cleared = ("cleared", String::new(), 1, String::new());
        assert_eq!(take_calls(), [canceled, cleared], "only the cancelled subtitle is told");
    });
}
