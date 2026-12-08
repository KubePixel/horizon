//! The server's own attachments (`Holder::Global`, Fabric's `GlobalAttachments`) sync like a
//! level's, but to every player wherever they are: a joining peer is sent the value whole, and
//! a change reaches a peer in another dimension too.
use super::transport_tests::{Route, VALUE, peer, store};
use horizon_core::nbt::Tag;
use horizon_mod_runtime::attachments::Holder;
use horizon_protocol::{
    attachment_sync,
    buf::{Codec, Ident, Reader},
    connection::Connection,
    packets::{Empty, play},
};
use std::time::{Duration, Instant};

const NAME: &str =
    "game::attachment_sync::global_tests::a_global_attachment_syncs_to_every_player_in_any_level";

/// The global values a peer is sent until `last`, in order; it answers a dimension change's
/// teleport so it stays placed.
fn global_values_until(c: &mut Connection, last: i32) -> Vec<i32> {
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut seen = Vec::new();
    while seen.last() != Some(&last) {
        assert!(Instant::now() < deadline, "never sent {last}: {seen:?}");
        let (id, body) = match c.recv() {
            Ok(packet) => packet,
            Err(error) if error.is_timed_out() => continue,
            Err(error) => panic!("peer receive failed: {error}"),
        };
        if id == horizon_protocol::ids::play::clientbound::CUSTOM_PAYLOAD {
            let mut reader = Reader::new(&body);
            if Ident::read(&mut reader).unwrap() == attachment_sync::CHANNEL {
                let message = attachment_sync::decode(reader.rest()).unwrap();
                if message.holder == Holder::Global {
                    seen.extend(message.changes.iter().filter_map(|change| {
                        match change.value.as_ref()?.get(&"n".into())? {
                            Tag::Int(n) => Some(*n),
                            _ => None,
                        }
                    }));
                }
                continue;
            }
        }
        match play::Clientbound::decode(id, &body).unwrap() {
            play::Clientbound::PlayerPosition(p) => {
                c.send(
                    &play::Serverbound::AcceptTeleportation(play::AcceptTeleportation {
                        id: p.teleport,
                        x: p.position[0],
                        y: p.position[1],
                        z: p.position[2],
                        yaw: p.yaw,
                        pitch: p.pitch,
                    })
                    .encode(),
                )
                .unwrap();
                c.send(&play::Serverbound::PlayerLoaded(Empty).encode())
                    .unwrap();
            }
            play::Clientbound::KeepAlive(p) => {
                c.send(&play::Serverbound::KeepAlive(p).encode()).unwrap()
            }
            play::Clientbound::Disconnect(p) => panic!("disconnected: {p:?}"),
            _ => {}
        }
    }
    seen
}

/// The server sets the global value.
fn set_global(game: &super::super::Game<'_>, value: i32) {
    game.integrated
        .as_ref()
        .unwrap()
        .call(move |server| VALUE.set(store(server), Holder::Global, value).unwrap())
        .unwrap();
}

#[test]
#[ignore = "daily"]
fn a_global_attachment_syncs_to_every_player_in_any_level() {
    std::env::var_os("HORIZON_TEST_RESOURCES")
        .expect("missing HORIZON_TEST_RESOURCES: a prepared 26.3 resource root");
    if super::super::native_entity_refs::tests::run_fresh_cases(
        NAME,
        "HORIZON_ATTACHMENT_SYNC_GLOBAL_CHILD",
        &["global"],
    ) {
        return;
    }
    let mods = vec![mod_api::ModEntry::new("sync_route", Box::new(Route))].into();
    mod_platform::testing::with_mods(mods, || {
        super::super::native_entity_refs::tests::with_client_game(|game| {
            game.settings.render_distance = 2;
            game.settings.simulation_distance = 2;
            let options = horizon_client::title::WorldOptions {
                world_type: horizon_client::save::WorldPreset::Flat,
                ..Default::default()
            };
            game.open_integrated(
                "sync_global",
                Some("Sync global"),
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
            // The window, over the integrated memory connection, keeps the synced copy.
            set_global(game, 5);
            let deadline = Instant::now() + Duration::from_secs(30);
            loop {
                game.poll_remote().unwrap();
                let held = game
                    .remote
                    .as_mut()
                    .and_then(|r| r.attachments.get_mut(&Holder::Global))
                    .map(|map| VALUE.get_existing(map, Holder::Global));
                if held == Some(Ok(Some(5))) {
                    break;
                }
                assert!(Instant::now() < deadline, "window holds {held:?}");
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
                .unwrap()
                .unwrap();
            let mut here = peer(port, "GlobalHere", true);
            let mut away = peer(port, "GlobalAway", true);
            // A joining peer is sent the whole value.
            assert_eq!(global_values_until(&mut here, 5), [5]);
            assert_eq!(global_values_until(&mut away, 5), [5]);
            game.integrated
                .as_ref()
                .unwrap()
                .call(|server| {
                    assert!(server.native_run_command(
                        "execute in minecraft:the_nether run tp GlobalAway 0 100 0"
                    ));
                })
                .unwrap();
            // Entering the Nether sends the value whole again; only then is the change made,
            // so the peer in the Nether hears of it from the Overworld's pass.
            assert_eq!(global_values_until(&mut away, 5), [5]);
            set_global(game, 6);
            assert_eq!(global_values_until(&mut here, 6).last(), Some(&6));
            assert_eq!(global_values_until(&mut away, 6).last(), Some(&6));
            drop((here, away));
            game.leave_server(None).unwrap();
        });
    });
}
