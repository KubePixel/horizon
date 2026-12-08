use crate::game::native_entity_refs::tests::with_game;
use mod_api::SpawnReason;

fn reason_of(game: &mut crate::game::Game<'_>, x: f64) -> Option<SpawnReason> {
    let id = game
        .mobs
        .iter()
        .find(|m| m.position.x == x && !m.removed)
        .expect("no mob there")
        .id;
    let mob = game.mob(game.entity(id).unwrap()).unwrap();
    mob.spawn_reason(game)
}

/// Fabric's `EntityLoadData.spawnReason`: `/summon` gives `Command` with or without NBT, a mob
/// built from saved data `Load`, and a mob made without a reason answers None.
#[test]
#[ignore = "daily"]
fn a_mob_tells_why_it_spawned() {
    with_game(|game| {
        game.build_registries();
        game.set_allow_commands(true);
        game.world
            .chunks
            .insert((0, 0), std::sync::Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        assert!(game.run_command("forceload add 0 0"));
        assert!(game.run_command("summon minecraft:pig 4.5 200 4.5 {NoAI:1b,NoGravity:1b}"));
        assert!(game.run_command("summon minecraft:pig 6.5 200 4.5"));
        assert_eq!(reason_of(game, 4.5), Some(SpawnReason::Command));
        assert_eq!(reason_of(game, 6.5), Some(SpawnReason::Command));
        let tag = game.mob_tree_nbt(game.mobs.iter().position(|m| m.position.x == 4.5).unwrap());
        let loaded =
            horizon_client::entity_nbt::mob_from_nbt(&tag, game.res.mob_types(), 900, None).unwrap();
        assert_eq!(loaded.spawn_reason, Some(SpawnReason::Load));
        let kind = game.res.mob_types().get("minecraft:pig").unwrap().clone();
        let mut plain = horizon_client::mobs::Mob::new(901, kind, horizon_core::geometry::Vec3::new(8.5, 200.0, 4.5), 0.0);
        plain.no_ai = true;
        game.mobs.push(plain);
        assert_eq!(reason_of(game, 8.5), None);
    });
}
