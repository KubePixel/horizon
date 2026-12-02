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

#[test]
#[ignore = "daily"]
fn a_carried_block_taken_out_is_gone_from_the_structure() {
    let root =
        std::env::temp_dir().join(format!("horizon-structure-remove-{}", std::process::id()));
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
        use mod_api::StructureRefusal as R;
        game.world_root = root.clone();
        game.world.carrier_data_existed_at_open = true;
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let registry = game.pack.assets.registry;
        game.world
            .set(2, 64, 2, registry.default_state("minecraft:stone").unwrap())
            .unwrap();
        game.world
            .set(3, 64, 2, registry.default_state("minecraft:dirt").unwrap())
            .unwrap();
        let level = game.level(game.dim.id()).unwrap();
        let lifted = game
            .level_assemble_structure(level, &[[2, 64, 2], [3, 64, 2]])
            .unwrap();
        assert_eq!(game.world.carried_collision.len(), 2);

        assert_eq!(
            game.level_remove_structure_cell(level, lifted, [1, 0, 0]),
            Ok("minecraft:dirt".into())
        );
        assert_eq!(
            game.world.carried_collision.len(),
            1,
            "it collides without it"
        );
        assert_eq!(
            game.level_clip_structures(level, [3.5, 70.0, 2.5], [3.5, 60.0, 2.5]),
            None
        );
        assert!(
            game.level_clip_structures(level, [2.5, 70.0, 2.5], [2.5, 60.0, 2.5])
                .is_some()
        );
        assert_eq!(
            game.level_remove_structure_cell(level, lifted, [1, 0, 0]),
            Err(R::Unsupported { pos: [1, 0, 0] })
        );
        assert_eq!(
            game.level_remove_structure_cell(level, lifted, [0, 0, 0]),
            Err(R::Empty),
            "its last block"
        );
        // It lands without the block taken out: that cell stays air.
        game.level_disassemble_structure(level, lifted, lifted.origin)
            .unwrap();
        let air = registry.default_state("minecraft:air").unwrap();
        assert_eq!(game.world.block(3, 64, 2), air);
        assert_eq!(
            game.world.block(2, 64, 2),
            registry.default_state("minecraft:stone").unwrap()
        );
    });
    let _ = std::fs::remove_dir_all(&root);
}

/// The crosshair on a moving structure's block outlines it where the structure is now.
#[test]
#[ignore = "daily"]
fn the_crosshair_outlines_a_carried_block() {
    let root =
        std::env::temp_dir().join(format!("horizon-structure-outline-{}", std::process::id()));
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
        game.world.set(4, 64, 6, stone).unwrap();
        let level = game.level(game.dim.id()).unwrap();
        let lifted = game.level_assemble_structure(level, &[[4, 64, 6]]).unwrap();
        assert_eq!(
            game.level_move_structure(level, lifted, [0.0, 1.0, 0.0]),
            Ok(1.0)
        );
        // The player stands north of it, its eyes level with the lifted stone, looking south.
        game.player = Some(
            horizon_client::motion::PlayerMotion::new(
                game.motion,
                horizon_core::geometry::Vec3::new(4.5, 64.0, 3.5),
            )
            .unwrap(),
        );
        game.block_reach = 4.5;
        game.yaw = 0.0;
        game.pitch = 0.0;
        let edges = game.structure_outline().expect("outlined");
        assert_eq!(edges.len(), 12, "a cube's edges");
        for e in &edges {
            for corner in [&e[0..3], &e[3..6]] {
                assert!((4.0..=5.0).contains(&corner[0]) && (65.0..=66.0).contains(&corner[1]));
                assert!((6.0..=7.0).contains(&corner[2]), "{e:?}");
            }
        }
        game.yaw = 180.0;
        assert_eq!(game.structure_outline(), None, "looking away");
    });
    let _ = std::fs::remove_dir_all(&root);
}

/// A moving structure's blocks between a blast and an entity shield it as world blocks do
/// (the blast's own rays: `a_blast_breaks_a_carried_weak_block_and_obsidian_holds`).
#[test]
#[ignore = "daily"]
fn a_carried_wall_shields_from_a_blast() {
    with_game(|game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let (center, min, max) = ([2.5, 65.0, 2.5], [7.2, 64.0, 2.2], [7.8, 65.8, 2.8]);
        assert_eq!(game.seen_percent(center, min, max), 1.0, "in the open");
        game.world.carried_collision = vec![horizon_core::geometry::Aabb::new(
            horizon_core::geometry::Vec3::new(5.0, 60.0, 0.0),
            horizon_core::geometry::Vec3::new(6.0, 70.0, 5.0),
        )];
        assert_eq!(
            game.seen_percent(center, min, max),
            0.0,
            "behind the carried wall"
        );
    });
}

/// A blast breaks a carried weak block out of its structure and drops it where it now stands;
/// a carried obsidian block survives and still shields.
#[test]
#[ignore = "daily"]
fn a_blast_breaks_a_carried_weak_block_and_obsidian_holds() {
    let root = std::env::temp_dir().join(format!("horizon-structure-blast-{}", std::process::id()));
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
        let registry = game.pack.assets.registry;
        let obsidian = registry.default_state("minecraft:obsidian").unwrap();
        let dirt = registry.default_state("minecraft:dirt").unwrap();
        game.world.set(7, 64, 8, obsidian).unwrap();
        game.world.set(10, 64, 8, dirt).unwrap();
        let level = game.level(game.dim.id()).unwrap();
        let lifted = game
            .level_assemble_structure(level, &[[7, 64, 8], [10, 64, 8]])
            .unwrap();
        assert_eq!(
            game.level_move_structure(level, lifted, [0.0, 1.0, 0.0]),
            Ok(1.0)
        );
        assert!(game.ui.rules.set(
            "block_explosion_drop_decay",
            horizon_client::gamerules::Value::Bool(false)
        ));
        game.options.dedicated = Some(Vec::new());
        let center = [8.5, 65.5, 8.5];
        let behind = [4.5, 65.5, 8.5];
        assert_eq!(game.seen_percent(center, behind, behind), 0.0, "behind the obsidian");
        let blocks = mod_api::ExplosionInteraction::Block;
        let settings = mod_api::ExplosionSettings::default();
        game.level_explode(level, None, center, 4.0, false, blocks, settings)
            .unwrap();
        assert_eq!(
            game.world.carried_collision.len(),
            1,
            "the dirt left the structure"
        );
        assert!(
            game.level_clip_structures(level, [10.5, 70.0, 8.5], [10.5, 60.0, 8.5])
                .is_none(),
            "no dirt where it stood"
        );
        assert!(
            game.level_clip_structures(level, [7.5, 70.0, 8.5], [7.5, 60.0, 8.5])
                .is_some(),
            "the obsidian stays"
        );
        assert_eq!(game.seen_percent(center, behind, behind), 0.0, "and still shields");
        let drop = game
            .dropped
            .iter()
            .find(|d| &*d.stack.item == "minecraft:dirt")
            .expect("the dirt dropped");
        assert!((drop.position.y - 65.0).abs() < 1.5, "{:?}", drop.position);
    });
    let _ = std::fs::remove_dir_all(&root);
}
