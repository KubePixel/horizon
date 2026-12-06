//! A moving structure read and grown through the level API: its pose, cells and world mapping
//! (`structure_pose`, `structure_cells`, `structure_to_world`), a block added with no world block
//! behind it (`add_structure_cell`), the handle's `lifted_origin`, and what stopped a step
//! (`move_structure_detailed`, `rotate_structure_detailed`).
use crate::game::native_entity_refs::tests::with_game;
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
fn a_structure_is_read_grown_and_mapped_to_the_world() {
    let root = world_root("horizon-structure-gaps-read");
    with_game(|game| {
        open(game, &root);
        let registry = game.pack.assets.registry;
        let stone = registry.default_state("minecraft:stone").unwrap();
        let planks = registry.default_state("minecraft:oak_planks").unwrap();
        let air = registry.default_state("minecraft:air").unwrap();
        let chest = registry.default_state("minecraft:chest").unwrap();
        game.world.set(8, 64, 8, stone).unwrap();
        game.world.set(9, 64, 8, stone).unwrap();
        let level = game.level(game.dim.id()).unwrap();
        let lifted = game
            .level_assemble_structure(level, &[[8, 64, 8], [9, 64, 8]])
            .unwrap();
        assert_eq!((lifted.origin, lifted.lifted_origin), ([8, 64, 8], [8, 64, 8]));

        // The pose and the cells as lifted.
        let pose = game.level_structure_pose(level, lifted).unwrap();
        assert_eq!(pose.translation, [8.0, 64.0, 8.0]);
        assert_eq!(pose.rotation, [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(pose.pivot, [0.0; 3]);
        let mut cells = game.level_structure_cells(level, lifted).unwrap();
        cells.sort_by_key(|cell| cell.0);
        let cells: Vec<_> = cells.into_iter().map(|c| (c.0, c.1)).collect();
        assert_eq!(cells, vec![([0, 0, 0], stone), ([1, 0, 0], stone)]);

        // A block with no world block behind it, and the refusals, each leaving it as it was.
        game.level_add_structure_cell(level, lifted, [0, 1, 0], planks, None).unwrap();
        let chest_data = horizon_core::nbt::Compound::from([(
            "id".into(),
            horizon_core::nbt::Tag::String("minecraft:chest".into()),
        )]);
        game.level_add_structure_cell(level, lifted, [0, 0, 1], chest, Some(chest_data.clone()))
            .unwrap();
        assert_eq!(game.level_structure_cells(level, lifted).unwrap().len(), 4);
        assert_eq!(
            game.level_structure_cell_data(level, lifted, [0, 0, 1]).unwrap().get(&"id".into()),
            chest_data.get(&"id".into())
        );
        assert_eq!(
            game.level_add_structure_cell(level, lifted, [0, 1, 0], stone, None),
            Err(StructureRefusal::Occupied { pos: [0, 1, 0] })
        );
        assert_eq!(
            game.level_add_structure_cell(level, lifted, [5, 5, 5], air, None),
            Err(StructureRefusal::Unsupported { pos: [5, 5, 5] })
        );
        assert_eq!(
            game.level_add_structure_cell(level, lifted, [5, 5, 5], chest, Some(Default::default())),
            Err(StructureRefusal::Unsupported { pos: [5, 5, 5] }),
            "a compound with no id"
        );
        assert_eq!(
            game.level_add_structure_cell(level, lifted, [200, 0, 0], stone, None),
            Err(StructureRefusal::TooLarge)
        );
        let stale = mod_api::StructureRef { generation: lifted.generation + 1, ..lifted };
        assert_eq!(
            game.level_add_structure_cell(level, stale, [7, 0, 0], stone, None),
            Err(StructureRefusal::UnknownStructure)
        );
        assert_eq!(game.level_structure_pose(level, stale), None);
        assert_eq!(game.level_structure_cells(level, stale), None);
        assert_eq!(game.level_structure_to_world(level, stale, [0.0; 3]), None);
        assert_eq!(game.level_structure_cells(level, lifted).unwrap().len(), 4);

        // After a move the handle's origin follows and `lifted_origin` stays.
        assert_eq!(game.level_move_structure(level, lifted, [1.0, 0.0, 0.0]), Ok(1.0));
        let current = game.live_structures[0].handle;
        assert_eq!((current.origin, current.lifted_origin), ([9, 64, 8], [8, 64, 8]));
        assert_eq!(game.level_structure_pose(level, lifted).unwrap().translation, [9.0, 64.0, 8.0]);
        near(game.level_structure_to_world(level, lifted, [0.5, 0.5, 0.5]).unwrap(), [9.5, 64.5, 8.5]);

        // A quarter turn about +y (the pivot is the local origin): local +x points to world -z.
        for _ in 0..18 {
            assert_eq!(game.level_rotate_structure(level, lifted, [0.0, 1.0, 0.0], 5.0), Ok(1.0));
        }
        let half = std::f64::consts::FRAC_1_SQRT_2;
        let pose = game.level_structure_pose(level, lifted).unwrap();
        near([pose.rotation[0], pose.rotation[2], 0.0], [half, half, 0.0]);
        near(game.level_structure_to_world(level, lifted, [1.0, 0.0, 0.0]).unwrap(), [9.0, 64.0, 7.0]);
        near(game.level_structure_direction_to_world(level, lifted, [1.0, 0.0, 0.0]).unwrap(), [0.0, 0.0, -1.0]);
        near(game.level_structure_direction_to_world(level, lifted, [0.0, 2.0, 0.0]).unwrap(), [0.0, 2.0, 0.0]);
    });
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
#[ignore = "daily"]
fn a_stopped_step_names_the_world_block_that_held_it() {
    let root = world_root("horizon-structure-gaps-blocker");
    with_game(|game| {
        open(game, &root);
        let stone = game.pack.assets.registry.default_state("minecraft:stone").unwrap();
        game.world.set(2, 64, 2, stone).unwrap();
        game.world.set(4, 64, 2, stone).unwrap();
        let level = game.level(game.dim.id()).unwrap();
        let lifted = game.level_assemble_structure(level, &[[2, 64, 2]]).unwrap();
        // A whole step names nothing; the next one meets the wall at x = 4.
        let moved = game.level_move_structure_detailed(level, lifted, [1.0, 0.0, 0.0]).unwrap();
        assert_eq!((moved.fraction, moved.blocker), (1.0, None));
        let held = game.level_move_structure_detailed(level, lifted, [1.0, 0.0, 0.0]).unwrap();
        assert!(held.fraction < 1.0, "{held:?}");
        assert_eq!(held.blocker, Some(StructureBlocker::Block([4, 64, 2])));
        // The old call answers the same fraction.
        let old = game.level_move_structure(level, lifted, [1.0, 0.0, 0.0]).unwrap();
        assert!(old < 1.0);
        // A turn that swings a corner into the wall names it too; the other way is free.
        let turned = game.level_rotate_structure_detailed(level, lifted, [0.0, 1.0, 0.0], 5.0).unwrap();
        assert!(turned.fraction < 1.0, "{turned:?}");
        assert_eq!(turned.blocker, Some(StructureBlocker::Block([4, 64, 2])));
        let free = game.level_rotate_structure_detailed(level, lifted, [0.0, 1.0, 0.0], -5.0).unwrap();
        assert_eq!((free.fraction, free.blocker), (1.0, None));
    });
    let _ = std::fs::remove_dir_all(&root);
}
