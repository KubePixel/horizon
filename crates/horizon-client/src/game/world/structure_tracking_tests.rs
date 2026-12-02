//! A moving structure reaches a Horizon client that was sent its chunk (`horizon:structures`):
//! whole once, then only its moves, then its removal when it lands.
use super::*;
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::lan::{
    Joined, NetConfig, Out, PlayerSender, guest::Guest, hub::HubConfig, structures,
};
use horizon_protocol::packets::{configuration::ClientInformation, play::Clientbound as C};
use std::sync::{Arc, atomic::AtomicI32, mpsc};

/// A placed Horizon guest of the hosted world that was sent chunk (0, 0), and what its client
/// is sent.
pub(in crate::game) fn horizon_guest(game: &mut Game<'_>) -> mpsc::Receiver<Out> {
    game.lan_host(
        crate::game::lan::LanSettings {
            port: 0,
            guest_commands: true,
            force_game_mode: false,
        },
        NetConfig {
            announce: false,
            ..NetConfig::loopback(0, "structures-test".into(), 2)
        },
        HubConfig {
            default_game_mode: 1,
            guest_commands: true,
            force_game_mode: false,
            hardcore: false,
            view_distance: 2,
            simulation_distance: 2,
            dimension: game.dim.id().to_string(),
            allow_flight: false,
            seed: 0,
            max_players: 3,
            integrated: false,
            levels: Default::default(),
            level_seeds: Default::default(),
        },
    )
    .unwrap();
    let (tx, rx) = mpsc::channel();
    let mut guest = Guest::new(
        Joined {
            conn: 7,
            uuid: horizon_protocol::crypto::offline_uuid("Watcher"),
            name: "Watcher".into(),
            properties: Vec::new(),
            info: ClientInformation::new(2),
            brand: "horizon".into(),
            sender: PlayerSender::new(tx, Arc::default()),
            latency: Arc::new(AtomicI32::new(0)),
            address: "127.0.0.1:25565".parse().unwrap(),
            expected: false,
        },
        7,
        [8.0, 64.0, 8.0],
        2,
    );
    guest.dimension = game.dim.id().to_string();
    guest.placed = true;
    guest.loaded = true;
    guest.sent_chunks.insert((0, 0));
    game.lan.as_mut().unwrap().hub.guests.push(guest);
    rx
}

/// The `horizon:structures` messages the guest was sent since the last call.
fn received(rx: &mpsc::Receiver<Out>) -> Vec<structures::Message> {
    let mut messages = Vec::new();
    for out in rx.try_iter() {
        let bodies = match out {
            Out::Packet(body) => vec![body],
            Out::Packets(more) => more,
            Out::Disconnect(_) => panic!("the guest was disconnected"),
        };
        for body in bodies {
            let mut reader = horizon_protocol::buf::Reader::new(&body);
            let id = reader.varint().unwrap();
            if let Ok(C::CustomPayload(p)) = C::decode(id, reader.rest())
                && p.channel == structures::CHANNEL
            {
                messages.push(structures::Message::decode(&p.data).unwrap());
            }
        }
    }
    messages
}

#[test]
#[ignore = "daily"]
fn a_horizon_client_sees_a_structure_lift_move_and_land() {
    let root = std::env::temp_dir().join(format!("horizon-structure-sync-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("data")).unwrap();
    crate::save::write_dat(
        &root.join("level.dat"),
        horizon_core::nbt::Tag::compound([(
            "Data",
            horizon_core::nbt::Tag::Compound(Default::default()),
        )]),
    )
    .unwrap();
    with_game(|game| {
        game.world_root = root.join("hosted");
        std::fs::create_dir_all(&game.world_root).unwrap();
        let rx = horizon_guest(game);
        game.world_root = root.clone();
        game.world.carrier_data_existed_at_open = true;
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let chest = game
            .pack
            .assets
            .registry
            .default_state("minecraft:chest")
            .unwrap();
        game.world.set(4, 64, 4, chest).unwrap();
        game.send_live_structures();
        assert!(received(&rx).is_empty(), "nothing to see yet");

        let level = game.level(game.dim.id()).unwrap();
        let structure = game.level_assemble_structure(level, &[[4, 64, 4]]).unwrap();
        game.send_live_structures();
        let mut assembler = structures::Assembler::default();
        let mut whole = None;
        let lifted = received(&rx);
        for message in lifted.clone() {
            if let Some(carrier) = assembler.take(&message).unwrap() {
                whole = Some(carrier);
            }
        }
        let whole = whole.expect("the client got the whole structure");
        assert_eq!(whole.cells().len(), 1);
        assert_eq!(whole.cells()[0].name(), "minecraft:chest");
        game.send_live_structures();
        assert!(received(&rx).is_empty(), "sent once");

        assert_eq!(
            game.level_move_structure(level, structure, [0.0, 1.0, 0.0]),
            Ok(1.0)
        );
        game.send_live_structures();
        let moved = received(&rx);
        assert!(
            matches!(&moved[..], [structures::Message::Placement { translation, .. }]
                if (translation[1] - whole.transform().translation().y - 1.0).abs() < 1e-9),
            "only its move: {moved:?}"
        );
        assert_eq!(
            game.level_move_structure(level, structure, [0.0, -1.0, 0.0]),
            Ok(1.0)
        );
        game.level_disassemble_structure(level, structure, structure.origin)
            .unwrap();
        game.send_live_structures();
        let landed = received(&rx);
        assert!(
            matches!(landed.last(), Some(structures::Message::Removed { .. })),
            "told it is gone: {landed:?}"
        );

        // A window applies the same messages to its own copy: the structure collides where the
        // server has it, moves with its placements and goes with its removal.
        game.options.execution_role = crate::game::execution_role::ExecutionRole::Client;
        let send = |game: &mut Game<'_>, messages: &[structures::Message]| {
            for message in messages {
                game.remote_structures(&message.encode());
            }
        };
        use horizon_core::geometry::Axis;
        let bottom = |game: &Game<'_>| game.world.carried_collision.first().map(|b| b.min(Axis::Y));
        send(game, &lifted);
        assert_eq!(game.live_structures.len(), 1);
        assert_eq!(bottom(game), Some(64.0), "the chest's box where it stands");
        send(game, &moved);
        assert_eq!(bottom(game), Some(65.0), "a block up");
        let mut stale = moved.clone();
        if let structures::Message::Placement {
            revision,
            translation,
            ..
        } = &mut stale[0]
        {
            *revision = 0;
            translation[1] += 10.0;
        }
        send(game, &stale);
        assert_eq!(
            bottom(game),
            Some(65.0),
            "an older placement changes nothing"
        );
        game.remote_structures(&[0xff, 1, 2]);
        send(game, &landed);
        assert!(game.live_structures.is_empty(), "gone with its removal");
        assert!(game.world.carried_collision.is_empty());
    });
    let _ = std::fs::remove_dir_all(&root);
}
