#![cfg(test)]
//! `ServerHost::entity_move_by` (`Entity.move(MoverType.SELF, delta)`): a mob and a hosted guest
//! player are moved by the delta, a wall stops the move and the displacement made comes back.
use crate::game::native_guest_turn_tests::with_guests;
use std::sync::Arc;

#[test]
#[ignore = "daily"]
fn entity_move_by_moves_mobs_and_guests_and_stops_at_a_wall() {
    with_guests(|game| {
        game.build_registries();
        game.set_allow_commands(true);
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        game.block_ticks
            .add_empty_chunk(horizon_core::position::ChunkPos::new(0, 0))
            .unwrap();
        assert!(game.run_command(
            "summon minecraft:pig 2.5 200 2.5 {NoAI:1b,NoGravity:1b,Silent:1b,PersistenceRequired:1b}"
        ));
        // A wall of stone, four blocks east of the pig's column.
        assert!(game.run_command("fill 6 199 1 6 202 4 minecraft:stone"));
        let id = game.mobs.iter().find(|m| !m.removed).map(|m| m.id).unwrap();
        let pig = game.entity(id).expect("the pig has a handle");
        let x = |game: &crate::game::Game<'_>| game.entity_position(pig).unwrap()[0];

        // Free air: the whole delta is made and the pig stands there.
        let moved = game.entity_move_by(pig, [1.0, 0.0, 0.0]).unwrap();
        assert_eq!(moved, [1.0, 0.0, 0.0]);
        assert!((x(game) - 3.5).abs() < 1e-9, "{}", x(game));

        // Into the wall: the stone at x = 6 stops the pig's half-width short of it.
        let moved = game.entity_move_by(pig, [5.0, 0.0, 0.0]).unwrap();
        assert!(moved[0] > 0.0 && moved[0] < 5.0, "{moved:?}");
        assert!((x(game) + 0.45 - 6.0).abs() < 1e-4, "pig stopped at {}", x(game));

        // A hosted guest player (entity id 12, at 3, 64, 5): moved the same way.
        let guest = game.entity(12).expect("the guest has a handle");
        let before = game.entity_position(guest).unwrap();
        let moved = game.entity_move_by(guest, [0.0, 0.0, 1.5]);
        let after = game.entity_position(guest).unwrap();
        assert_eq!(moved, Some([0.0, 0.0, 1.5]));
        assert!((after[2] - before[2] - 1.5).abs() < 1e-9, "{before:?} -> {after:?}");

        // A delta that is not finite is refused.
        assert_eq!(game.entity_move_by(pig, [f64::NAN, 0.0, 0.0]), None);
    });
}
