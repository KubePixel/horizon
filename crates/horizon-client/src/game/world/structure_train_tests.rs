//! What a train needs of a moving structure: an absolute orientation set along with a move
//! (`move_structure_oriented`) and a seat that rides with it (`mount_structure_seat`).
use crate::game::native_entity_refs::tests::{bind_local_player, with_game};
use horizon_client::motion::PlayerMotion;
use horizon_core::geometry::Vec3;
use mod_api::{StructureBlocker, StructureRefusal};
use std::sync::Arc;

fn world_root(name: &str) -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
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
    root
}

fn near(a: [f64; 3], b: [f64; 3]) {
    assert!(
        a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6),
        "{a:?} != {b:?}"
    );
}

trait Arr {
    fn to_array(self) -> [f64; 3];
}
impl Arr for Vec3 {
    fn to_array(self) -> [f64; 3] {
        [self.x, self.y, self.z]
    }
}

fn open(game: &mut crate::game::Game<'_>, root: &std::path::Path) {
    game.world_root = root.to_owned();
    game.world.carrier_data_existed_at_open = true;
    game.options.dedicated = Some(Vec::new());
    game.world
        .chunks
        .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
}

#[test]
#[ignore = "daily"]
fn a_structure_follows_a_slope_and_a_curve_in_steps() {
    let root = world_root("horizon-structure-orientation");
    with_game(|game| {
        open(game, &root);
        let stone = game
            .pack
            .assets
            .registry
            .default_state("minecraft:stone")
            .unwrap();
        game.world.set(8, 64, 8, stone).unwrap();
        let level = game.level(game.dim.id()).unwrap();
        let car = game.level_assemble_structure(level, &[[8, 64, 8]]).unwrap();

        // Yaw and pitch reached 3 degrees at a time, each step also moving the car a fifth of a block.
        for step in 1..=30 {
            let a = 3.0 * f64::from(step);
            let moved = game
                .level_move_structure_oriented(level, car, [0.0, 0.0, 0.2], a, a, 0.0)
                .unwrap();
            assert_eq!((moved.fraction, moved.blocker), (1.0, None), "step {step}");
        }
        // A quarter yaw takes local +x to world -z; a quarter pitch (after it) takes local +y
        // to the yawed +z: the structure is turned by roll, pitch, then yaw.
        near(
            game.level_structure_direction_to_world(level, car, [1.0, 0.0, 0.0])
                .unwrap(),
            [0.0, 0.0, -1.0],
        );
        near(
            game.level_structure_direction_to_world(level, car, [0.0, 1.0, 0.0])
                .unwrap(),
            [1.0, 0.0, 0.0],
        );
        near(
            game.level_structure_pose(level, car).unwrap().translation,
            [8.0, 64.0, 14.0],
        );
        // The same orientation again turns nothing and still moves.
        let held = game
            .level_move_structure_oriented(level, car, [0.0, 0.0, 0.0], 90.0, 90.0, 0.0)
            .unwrap();
        assert_eq!(held.fraction, 1.0);

        // A turn of more than 5 degrees from where it is, or a non-finite angle, is refused
        // whole: nothing moved.
        let pose = game.level_structure_pose(level, car).unwrap();
        assert_eq!(
            game.level_move_structure_oriented(level, car, [1.0, 0.0, 0.0], 0.0, 0.0, 0.0),
            Err(StructureRefusal::TooLarge)
        );
        assert_eq!(
            game.level_move_structure_oriented(level, car, [1.0, 0.0, 0.0], f64::NAN, 0.0, 0.0),
            Err(StructureRefusal::Failed)
        );
        assert_eq!(game.level_structure_pose(level, car).unwrap(), pose);
    });
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
#[ignore = "daily"]
fn a_turn_against_a_wall_stops_and_names_it() {
    let root = world_root("horizon-structure-orientation-wall");
    with_game(|game| {
        open(game, &root);
        let stone = game
            .pack
            .assets
            .registry
            .default_state("minecraft:stone")
            .unwrap();
        game.world.set(2, 64, 2, stone).unwrap();
        game.world.set(4, 64, 2, stone).unwrap();
        let level = game.level(game.dim.id()).unwrap();
        let car = game.level_assemble_structure(level, &[[2, 64, 2]]).unwrap();
        game.level_move_structure(level, car, [1.0, 0.0, 0.0])
            .unwrap();
        let turned = game
            .level_move_structure_oriented(level, car, [0.0; 3], 5.0, 0.0, 0.0)
            .unwrap();
        assert!(turned.fraction < 1.0, "{turned:?}");
        assert_eq!(turned.blocker, Some(StructureBlocker::Block([4, 64, 2])));
        // The way round is free.
        let free = game
            .level_move_structure_oriented(level, car, [0.0; 3], -5.0, 0.0, 0.0)
            .unwrap();
        assert_eq!(free.fraction, 1.0);
    });
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
#[ignore = "daily"]
fn a_seated_player_rides_with_the_structure_and_gets_off_on_sneak() {
    let root = world_root("horizon-structure-seat");
    with_game(|game| {
        open(game, &root);
        game.player = Some(PlayerMotion::new(game.motion, Vec3::ZERO).unwrap());
        bind_local_player(game, 7, 7);
        game.lan_acting_name = Some("rider".into());
        game.lan_acting_permission = Some(4);
        let stone = game
            .pack
            .assets
            .registry
            .default_state("minecraft:stone")
            .unwrap();
        game.world.set(8, 64, 8, stone).unwrap();
        let level = game.level(game.dim.id()).unwrap();
        let car = game.level_assemble_structure(level, &[[8, 64, 8]]).unwrap();
        let player = game.native_acting_player().unwrap();

        // Seated at the top of the block: the feet are there, riding the seat.
        assert_eq!(
            game.level_mount_structure_seat(level, car, player, [f64::NAN, 1.0, 0.5]),
            Err(StructureRefusal::Failed)
        );
        game.level_mount_structure_seat(level, car, player, [0.5, 1.0, 0.5])
            .unwrap();
        assert!(game.riding.is_some());
        near(
            game.player.as_ref().unwrap().position.to_array(),
            [8.5, 65.0, 8.5],
        );

        // The structure moves and turns; the seat follows and the rider with it each tick, and
        // a fall in progress ends.
        assert_eq!(
            game.level_move_structure(level, car, [1.0, 0.0, 0.0]),
            Ok(1.0)
        );
        game.player.as_mut().unwrap().fall_distance = 12.0;
        game.tick_seat_riding(crate::game::Keys::default()).unwrap();
        near(
            game.player.as_ref().unwrap().position.to_array(),
            [9.5, 65.0, 8.5],
        );
        assert_eq!(game.player.as_ref().unwrap().fall_distance, 0.0);
        game.level_move_structure_oriented(level, car, [0.0; 3], 5.0, 0.0, 0.0)
            .unwrap();
        game.tick_seat_riding(crate::game::Keys::default()).unwrap();
        let rotated = game
            .level_structure_to_world(level, car, [0.5, 1.0, 0.5])
            .unwrap();
        near(game.player.as_ref().unwrap().position.to_array(), rotated);

        // Sneaking gets off; the next tick frees the seat and its stand.
        let keys = crate::game::Keys {
            shift: true,
            ..Default::default()
        };
        assert!(game.tick_seat_riding(keys).is_none());
        assert!(game.riding.is_none());
        game.tick_live_structures();
        assert!(game.structure_seats.is_empty());

        // Dismounting through the API, and the seat going with its structure.
        game.level_mount_structure_seat(level, car, player, [0.5, 1.0, 0.5])
            .unwrap();
        assert_eq!(game.level_dismount_structure_seat(level, player), Ok(true));
        assert!(game.riding.is_none() && game.structure_seats.is_empty());
        assert_eq!(game.level_dismount_structure_seat(level, player), Ok(false));
        game.level_mount_structure_seat(level, car, player, [0.5, 1.0, 0.5])
            .unwrap();
        game.level_land_structure(level, car).unwrap();
        game.tick_live_structures();
        assert!(game.riding.is_none() && game.structure_seats.is_empty());
        game.native_removals_flush();
        assert!(game.armor_stands.is_empty(), "the seat's stand is gone");
    });
    let _ = std::fs::remove_dir_all(&root);
}
