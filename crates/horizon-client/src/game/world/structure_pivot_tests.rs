//! A moving structure's pivot (`assemble_structure_with_pivot`, `set_structure_pivot`) and landing
//! a turned structure at its nearest quarter turn (`land_structure`).
use crate::game::native_entity_refs::tests::with_game;
use horizon_core::geometry::Vec3;
use mod_api::StructureRefusal;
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

fn near(a: Vec3, b: [f64; 3]) {
    assert!(
        (a.x - b[0]).abs() < 1e-6 && (a.y - b[1]).abs() < 1e-6 && (a.z - b[2]).abs() < 1e-6,
        "{a:?} != {b:?}"
    );
}

#[test]
#[ignore = "daily"]
fn a_structure_turns_about_the_pivot_it_was_assembled_with_and_set_to() {
    let root = world_root("horizon-structure-pivot");
    with_game(|game| {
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
        game.world.set(4, 64, 4, stone).unwrap();
        game.world.set(5, 64, 4, stone).unwrap();
        let level = game.level(game.dim.id()).unwrap();
        let cells = [[4, 64, 4], [5, 64, 4]];
        assert_eq!(
            game.level_assemble_structure_with_pivot(level, &cells, [f64::NAN, 0.0, 0.0]),
            Err(StructureRefusal::Failed)
        );
        assert_eq!(game.world.block(4, 64, 4), stone, "a refusal moves nothing");

        // The hub is the centre of the second block.
        let structure = game
            .level_assemble_structure_with_pivot(level, &cells, [5.5, 64.5, 4.5])
            .unwrap();
        assert_eq!(structure.origin, [4, 64, 4]);
        let turn_degrees = |game: &mut crate::game::Game<'_>, steps: u32| {
            for _ in 0..steps {
                assert_eq!(
                    game.level_rotate_structure(level, structure, [0.0, 1.0, 0.0], 5.0),
                    Ok(1.0)
                );
            }
        };
        turn_degrees(game, 18);
        let placed = |game: &crate::game::Game<'_>, local: [f64; 3]| {
            game.live_structures[0]
                .carrier
                .transform()
                .to_world(Vec3::new(local[0], local[1], local[2]))
        };
        // A positive turn about Y takes -X of the hub to +Z: the first block's centre goes round
        // the hub with no move to put it back, and the hub's own block stays.
        near(placed(game, [1.5, 0.5, 0.5]), [5.5, 64.5, 4.5]);
        near(placed(game, [0.5, 0.5, 0.5]), [5.5, 64.5, 5.5]);

        // Moving the pivot rewrites the placement and moves no block, turned or not.
        let before: Vec<_> = [[0.5, 0.5, 0.5], [1.5, 0.5, 0.5], [3.0, 2.0, -1.0]]
            .iter()
            .map(|p| placed(game, *p))
            .collect();
        assert_eq!(
            game.level_set_structure_pivot(level, structure, [4.5, 64.5, 4.5]),
            Ok(())
        );
        for (p, was) in [[0.5, 0.5, 0.5], [1.5, 0.5, 0.5], [3.0, 2.0, -1.0]]
            .iter()
            .zip(before)
        {
            near(placed(game, *p), [was.x, was.y, was.z]);
        }
        // The new pivot is a local point: world (4.5, 64.5, 4.5) is local (1.5, 0.5, -0.5) of
        // the turned structure.
        near(
            game.live_structures[0].carrier.transform().pivot(),
            [1.5, 0.5, -0.5],
        );
        // The next turn is about the new pivot: the first block's centre, at world
        // (5.5, 64.5, 5.5) where it stands, stays put.
        assert_eq!(
            game.level_set_structure_pivot(level, structure, [5.5, 64.5, 5.5]),
            Ok(())
        );
        turn_degrees(game, 18);
        near(placed(game, [0.5, 0.5, 0.5]), [5.5, 64.5, 5.5]);
        // A pivot that isn't finite, and a handle that isn't live.
        assert_eq!(
            game.level_set_structure_pivot(level, structure, [0.0, f64::INFINITY, 0.0]),
            Err(StructureRefusal::Failed)
        );
        let stale = mod_api::StructureRef {
            generation: structure.generation + 1,
            ..structure
        };
        assert_eq!(
            game.level_set_structure_pivot(level, stale, [0.0; 3]),
            Err(StructureRefusal::UnknownStructure)
        );
    });
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
#[ignore = "daily"]
fn a_turned_structure_lands_at_the_nearest_quarter_turn_with_its_states_turned() {
    let root = world_root("horizon-structure-land");
    with_game(|game| {
        game.world_root = root.clone();
        game.world.carrier_data_existed_at_open = true;
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let registry = game.pack.assets.registry;
        let stairs = registry.default_state("minecraft:oak_stairs").unwrap();
        let north =
            crate::game::native_hooks::with_property(registry, stairs, "facing", "north").unwrap();
        let log = registry.default_state("minecraft:oak_log").unwrap();
        let log_x = crate::game::native_hooks::with_property(registry, log, "axis", "x").unwrap();
        let stone = registry.default_state("minecraft:stone").unwrap();
        game.world.set(4, 64, 4, north).unwrap();
        game.world.set(5, 64, 4, log_x).unwrap();
        let level = game.level(game.dim.id()).unwrap();
        let structure = game
            .level_assemble_structure_with_pivot(level, &[[4, 64, 4], [5, 64, 4]], [5.5, 64.5, 4.5])
            .unwrap();
        // 80 degrees about Y: the quarter turn nearest is 90.
        for _ in 0..16 {
            game.level_rotate_structure(level, structure, [0.0, 1.0, 0.0], 5.0)
                .unwrap();
        }
        let facing = |game: &crate::game::Game<'_>, pos: [i32; 3], key: &str| {
            let state = game.world.block(pos[0], pos[1], pos[2]);
            registry
                .state(state)
                .unwrap()
                .properties
                .get(key)
                .map(|v| v.to_string())
        };
        // The first block's turned centre is in (5, 64, 5); a block there refuses the landing
        // whole and the structure keeps flying.
        game.world.set(5, 64, 5, stone).unwrap();
        assert_eq!(
            game.level_land_structure(level, structure),
            Err(StructureRefusal::Occupied { pos: [5, 64, 5] })
        );
        assert_eq!(
            game.level_structures(level),
            Some(vec![game.live_structures[0].handle])
        );
        game.world
            .set(5, 64, 5, registry.default_state("minecraft:air").unwrap())
            .unwrap();
        assert_eq!(game.level_land_structure(level, structure), Ok(()));
        // The hub's log kept its place and lay along x; turned a quarter about Y it lies along z.
        assert_eq!(facing(game, [5, 64, 5], "facing"), Some("west".to_owned()));
        assert_eq!(facing(game, [5, 64, 4], "axis"), Some("z".to_owned()));
        assert_eq!(
            registry.state(game.world.block(5, 64, 4)).unwrap().name,
            "minecraft:oak_log"
        );
        assert_eq!(
            game.world.block(4, 64, 4),
            registry.default_state("minecraft:air").unwrap()
        );
        assert_eq!(game.level_structures(level), Some(vec![]));
        assert_eq!(
            game.level_land_structure(level, structure),
            Err(StructureRefusal::UnknownStructure),
            "a spent handle"
        );
    });
    let _ = std::fs::remove_dir_all(&root);
}
