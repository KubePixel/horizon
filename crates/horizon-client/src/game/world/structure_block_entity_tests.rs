//! A carried chest is drawn by the chest renderer, where its structure stands.
use crate::game::native_entity_refs::tests::with_client_game;
use std::sync::Arc;

/// The vertex count and mean x of what `live_structure_geometry` draws (camera at the origin).
fn drawn(game: &crate::game::Game) -> (usize, f32) {
    let mut out = Vec::new();
    game.live_structure_geometry(glam::DVec3::ZERO, 1.0, &mut out);
    let sum: f32 = out.iter().map(|v| v.pos[0]).sum();
    (out.len(), sum / out.len().max(1) as f32)
}

#[test]
#[ignore = "daily"]
fn a_carried_chest_is_drawn_with_its_structure() {
    let root = std::env::temp_dir().join(format!("horizon-structure-chest-{}", std::process::id()));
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
    with_client_game(|game| {
        // Resources loaded for drawing (the block-entity renderer), the level API of a server.
        game.options.execution_role = crate::game::execution_role::ExecutionRole::IntegratedServer;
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
        game.world.set(2, 64, 2, chest).unwrap();
        // The harness atlas is empty: give the chest renderer the sprite it looks up.
        for name in ["normal", "christmas"] {
            game.gui.atlas.sprites.insert(
                format!("entity/chest/{name}"),
                horizon_client::hud::Rect {
                    u0: 0.0,
                    v0: 0.0,
                    u1: 1.0,
                    v1: 1.0,
                    w: 64,
                    h: 64,
                },
            );
        }
        let level = game.level(game.dim.id()).unwrap();
        assert_eq!(drawn(game).0, 0, "nothing carried, nothing drawn");
        let lifted = game.level_assemble_structure(level, &[[2, 64, 2]]).unwrap();
        let (count, x) = drawn(game);
        assert!(count > 0, "the chest body is drawn");
        assert!((1.0..4.0).contains(&x), "at the structure: {x}");
        assert_eq!(
            game.level_move_structure(level, lifted, [1.0, 0.0, 0.0]),
            Ok(1.0)
        );
        let (moved, x2) = drawn(game);
        assert_eq!(moved, count);
        assert!((x2 - x - 1.0).abs() < 0.01, "moves with it: {x} -> {x2}");
    });
    let _ = std::fs::remove_dir_all(&root);
}
