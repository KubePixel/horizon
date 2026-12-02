//! A player's use click meets a moving structure's block (`structure_block_use`).
use crate::game::native_entity_refs::tests::with_game;
use horizon_protocol::packets::play::{self, Serverbound as S};
use mod_api::{Hooks, ModEntry, ServerHost, StructureBlockAttackEvent, StructureBlockUseEvent};
use std::sync::{Arc, Mutex};

type Uses = Arc<Mutex<Vec<([i32; 3], mod_api::BlockFace, String)>>>;
struct Listen(Uses);
#[mod_api::__subscriptions]
impl Hooks for Listen {
    fn structure_block_use(&self, _: &mut dyn ServerHost, event: &mut StructureBlockUseEvent<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((event.local, event.face, event.hand.to_string()));
    }
    fn structure_block_attack(
        &self,
        _: &mut dyn ServerHost,
        event: &mut StructureBlockAttackEvent,
    ) {
        self.0
            .lock()
            .unwrap()
            .push((event.local, event.face, "attack".to_string()));
    }
}

#[test]
#[ignore = "daily"]
fn a_player_clicking_a_carried_block_reaches_the_hook() {
    let root = std::env::temp_dir().join(format!("horizon-structure-use-{}", std::process::id()));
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
    let uses = Uses::default();
    let mods = vec![ModEntry::new("listen", Box::new(Listen(uses.clone())))];
    mod_platform::testing::with_mods(mods.into(), || {
        with_game(|game| {
            game.world_root = root.join("hosted");
            std::fs::create_dir_all(&game.world_root).unwrap();
            let _rx = crate::game::structure_tracking_tests::horizon_guest(game);
            game.world_root = root.clone();
            game.world.carrier_data_existed_at_open = true;
            game.world
                .chunks
                .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
            let stone = game
                .pack
                .assets
                .registry
                .default_state("minecraft:stone")
                .unwrap();
            game.world.set(7, 65, 10, stone).unwrap();
            game.world.set(7, 65, 12, stone).unwrap();
            let level = game.level(game.dim.id()).unwrap();
            game.level_assemble_structure(level, &[[7, 65, 10]])
                .unwrap();
            // The guest stands two blocks north of it, looking south at its north face.
            let host = game.lan.as_mut().unwrap();
            host.hub.guests.update(0, |g| {
                g.position = [7.5, 64.0, 8.5];
                g.yaw = 0.0;
                g.pitch = 0.0;
            });
            // A use packet carries the look it was made at; the server casts from it.
            let use_item = |hand, pitch| {
                S::UseItem(play::UseItem {
                    hand,
                    sequence: 1,
                    yaw: 0.0,
                    pitch,
                })
            };
            game.lan_guest_packet(7, use_item(1, 0.0));
            assert_eq!(
                *uses.lock().unwrap(),
                vec![([0, 0, 0], mod_api::BlockFace::North, "offhand".to_string())]
            );
            // A swing at it is heard as an attack, and the world stone behind it can't be dug.
            game.lan_guest_packet(7, S::Punch(horizon_protocol::packets::Empty));
            let dig = S::PlayerAction(play::PlayerAction {
                action: 0,
                pos: [7, 65, 12],
                direction: 2,
                sequence: 2,
            });
            game.lan_guest_packet(7, dig);
            assert_eq!(
                game.world.block(7, 65, 12),
                stone,
                "the carried block is in the way"
            );
            assert_eq!(
                uses.lock().unwrap()[1],
                ([0, 0, 0], mod_api::BlockFace::North, "attack".to_string())
            );
            uses.lock().unwrap().clear();
            // Looking straight up, the ray misses it: nothing more is heard.
            game.lan
                .as_mut()
                .unwrap()
                .hub
                .guests
                .update(0, |g| g.pitch = -90.0);
            game.lan_guest_packet(7, S::Punch(horizon_protocol::packets::Empty));
            game.lan_guest_packet(7, use_item(0, -90.0));
            assert!(uses.lock().unwrap().is_empty());
        });
    });
    let _ = std::fs::remove_dir_all(&root);
}
