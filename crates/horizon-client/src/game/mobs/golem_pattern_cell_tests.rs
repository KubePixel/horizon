#![cfg(test)]
//! `block_pattern_cell` through the game's golem build (`CarvedPumpkinBlock.trySpawnGolem`
//! and `canSpawnGolem`): vanilla wants air beside the iron golem's legs, a mod that answers
//! the cell may accept short grass there.
use super::Game;
use crate::game::native_machines::tests::server_game;
use std::sync::{Arc, Mutex};

const HEAD: [i32; 3] = [8, 66, 8];
/// Beside the leg, a '~' cell of `~^~ / ### / ~#~` with the arms along x.
const GRASS: [i32; 3] = [7, 64, 8];

/// Accepts the grass beside the legs of an iron golem, and keeps which patterns
/// (`base` or full) asked for it.
struct Relaxed(Arc<Mutex<Vec<bool>>>);
#[mod_api::__subscriptions]
impl mod_api::Hooks for Relaxed {
    fn block_pattern_cell(
        &self,
        _: &dyn mod_api::Host,
        e: &mut mod_api::BlockPatternCellEvent<'_>,
    ) {
        if e.pattern == "minecraft:iron_golem" && e.key == '~' && e.pos == GRASS {
            self.0.lock().unwrap().push(e.base);
            e.matches = true;
        }
    }
}

/// The T of iron blocks under `HEAD` with short grass at `GRASS`; the head spot empty.
fn build_body(game: &mut Game<'_>) {
    let registry = game.pack.assets.registry;
    let iron = registry.default_state("minecraft:iron_block").unwrap();
    let grass = registry.default_state("minecraft:short_grass").unwrap();
    let dirt = registry.default_state("minecraft:dirt").unwrap();
    for x in 6..=10 {
        game.world.set(x, 63, HEAD[2], dirt).unwrap();
    }
    for p in [[7, 65, 8], [8, 65, 8], [9, 65, 8], [8, 64, 8]] {
        game.world.set(p[0], p[1], p[2], iron).unwrap();
    }
    game.world.set(GRASS[0], GRASS[1], GRASS[2], grass).unwrap();
}

fn iron_golems(game: &Game<'_>) -> usize {
    game.mobs
        .iter()
        .filter(|m| m.kind.id == "minecraft:iron_golem")
        .count()
}

/// Placing the head on a T with grass beside a leg: vanilla builds nothing and a
/// dispenser would not place the head (`canSpawnGolem`), a mod accepting that cell gets
/// both, through the full and the base pattern.
#[test]
#[ignore = "daily"]
fn a_mod_accepts_grass_beside_the_iron_golems_legs() {
    let carved = |game: &Game<'_>| {
        game.pack
            .assets
            .registry
            .default_state("minecraft:carved_pumpkin")
            .unwrap()
    };
    let mut game = server_game();
    build_body(&mut game);
    assert!(!game.can_spawn_golem(HEAD), "vanilla: grass is not air");
    let head = carved(&game);
    game.set_golem_head(HEAD, head).unwrap();
    assert_eq!(iron_golems(&game), 0, "vanilla builds no golem");
    assert_eq!(
        game.world.block(HEAD[0], HEAD[1], HEAD[2]),
        head,
        "the head stays"
    );

    let asked = Arc::new(Mutex::new(Vec::new()));
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new(
        "relaxed",
        Box::new(Relaxed(asked.clone())),
    )]
    .into();
    mod_platform::testing::with_mods(mods, || {
        let mut game = server_game();
        build_body(&mut game);
        assert!(
            game.can_spawn_golem(HEAD),
            "the base pattern takes the grass"
        );
        let head = carved(&game);
        game.set_golem_head(HEAD, head).unwrap();
        assert_eq!(iron_golems(&game), 1, "the mod's answer builds the golem");
        let air = game.world.air;
        assert_eq!(
            game.world.block(HEAD[0], HEAD[1], HEAD[2]),
            air,
            "head used up"
        );
    });
    let asked = asked.lock().unwrap();
    assert!(asked.contains(&true) && asked.contains(&false), "{asked:?}");
}
