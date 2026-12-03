#![cfg(test)]
//! Host methods added for porters: fluid-aware level rays, entity type categories, arming the
//! village siege and playing a sound without one player.
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::chunk::Chunk;
use mod_api::{BlockFace, ClipBlock, ClipFluid, MobCategory};
use std::sync::Arc;

#[test]
#[ignore = "daily"]
fn a_ray_stops_at_water_only_when_the_fluid_mode_says_so() {
    with_game(|game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
        let level = game.level(game.dim.id()).unwrap();
        let water = game
            .pack
            .assets
            .registry
            .default_state("minecraft:water")
            .unwrap();
        game.world.set(1, 64, 0, water).unwrap();
        let (from, to) = ([0.5, 64.5, 0.5], [2.5, 64.5, 0.5]);
        let clip = |game: &mut super::Game<'_>, fluid| {
            level
                .clip(game, from, to, ClipBlock::Collider, fluid)
                .unwrap()
        };
        assert!(clip(game, ClipFluid::None).miss);
        for fluid in [ClipFluid::Any, ClipFluid::Water, ClipFluid::SourceOnly] {
            let hit = clip(game, fluid);
            assert!(!hit.miss, "{fluid:?}");
            assert_eq!((hit.block, hit.face), ([1, 64, 0], BlockFace::West));
        }
    });
}

#[test]
#[ignore = "daily"]
fn entity_types_answer_their_category_by_key() {
    with_game(|game| {
        game.load_entity_types();
        assert_eq!(
            game.entity_type_category("minecraft:zombie_horse"),
            Some(MobCategory::Monster)
        );
        assert_eq!(
            game.entity_type_category("minecraft:cow"),
            Some(MobCategory::Creature)
        );
        assert_eq!(
            game.entity_type_category("minecraft:cod"),
            Some(MobCategory::WaterAmbient)
        );
        assert_eq!(
            game.entity_type_category("minecraft:ender_dragon"),
            Some(MobCategory::Monster)
        );
        assert_eq!(
            game.entity_type_category("minecraft:item"),
            Some(MobCategory::Misc)
        );
        assert_eq!(game.entity_type_category("minecraft:nope"), None);
    });
}

#[test]
#[ignore = "daily"]
fn the_village_siege_arms_in_the_open_overworld_only() {
    with_game(|game| {
        let level = game.level(game.dim.id()).unwrap();
        assert_eq!(
            game.level_arm_village_siege(level),
            game.dim == crate::game::Dim::Overworld
        );
        // No LAN host in a test: the sound is not queued, and nothing panics.
        assert!(!game.level_play_sound_except(
            level,
            1,
            "minecraft:block.lava.extinguish",
            [0.0; 3],
            mod_api::SoundSource::Blocks,
            1.0,
            1.0
        ));
    });
}
