//! `level.clip_structures`: a ray meets a moving structure's blocks where it stands, and passes
//! through the gaps between them.
use crate::game::native_entity_refs::tests::with_game;
use std::sync::Arc;

#[test]
#[ignore = "daily"]
fn a_ray_hits_a_moving_structure_where_it_stands() {
    let root = std::env::temp_dir().join(format!("horizon-structure-clip-{}", std::process::id()));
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
        game.world.set(2, 64, 2, stone).unwrap();
        game.world.set(4, 64, 2, stone).unwrap();
        let level = game.level(game.dim.id()).unwrap();
        let lifted = game
            .level_assemble_structure(level, &[[2, 64, 2], [4, 64, 2]])
            .unwrap();
        assert_eq!(
            game.level_move_structure(level, lifted, [0.0, 1.0, 0.0]),
            Ok(1.0)
        );

        // Straight down onto the first block, now a block higher: its top face at y = 66.
        let hit = game
            .level_clip_structures(level, [2.5, 70.0, 2.5], [2.5, 60.0, 2.5])
            .expect("hits the lifted stone");
        assert_eq!(
            (hit.structure.uuid, hit.structure.generation),
            (lifted.uuid, lifted.generation)
        );
        assert_eq!(
            hit.structure.origin,
            [2, 65, 2],
            "the handle where it stands now"
        );
        assert_eq!(hit.local, [0, 0, 0]);
        assert_eq!(hit.face, mod_api::BlockFace::Up);
        assert!((hit.location[1] - 66.0).abs() < 1e-9, "{:?}", hit.location);
        // From the west along x: the nearer block first, entered through its west face.
        let hit = game
            .level_clip_structures(level, [0.0, 65.5, 2.5], [8.0, 65.5, 2.5])
            .unwrap();
        assert_eq!((hit.local, hit.face), ([0, 0, 0], mod_api::BlockFace::West));
        // Down through the gap between the blocks, and where they stood before the move.
        assert_eq!(
            game.level_clip_structures(level, [3.5, 70.0, 2.5], [3.5, 60.0, 2.5]),
            None
        );
        assert_eq!(
            game.level_clip_structures(level, [2.5, 64.5, 0.0], [2.5, 64.5, 5.0]),
            None
        );
        // Refusals: a ray that isn't finite, or past the reach.
        assert_eq!(
            game.level_clip_structures(level, [f64::NAN, 70.0, 2.5], [2.5, 60.0, 2.5]),
            None
        );
        assert_eq!(
            game.level_clip_structures(level, [2.5, 2000.0, 2.5], [2.5, 60.0, 2.5]),
            None
        );
    });
    let _ = std::fs::remove_dir_all(&root);
}
