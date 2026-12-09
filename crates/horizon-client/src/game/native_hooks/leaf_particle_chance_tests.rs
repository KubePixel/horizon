#![cfg(test)]
//! `leaf_particle_chance` (`LeavesBlock.makeFallingLeavesParticles`): the display tick asks the
//! mods for the falling-leaf chance of each leaves pick, and their answer decides the particles.
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::{
    animate_tick::{AnimateContext, AnimateTables, animate_scene},
    chunk::Chunk,
    particles::{ParticleEngine, ParticleType},
};
use mod_api::{BlockPos, Hooks, LeafParticleChanceEvent, LoopContext, ModEntry};
use std::sync::{Arc, Mutex};

/// What the mod heard (position and incoming chance) and the chance it answers.
#[derive(Clone, Default)]
struct Leaves {
    heard: Arc<Mutex<Vec<(BlockPos, f32)>>>,
    answer: Arc<Mutex<f32>>,
}
#[mod_api::__subscriptions]
impl Hooks for Leaves {
    fn leaf_particle_chance(&self, _: &dyn LoopContext, event: &mut LeafParticleChanceEvent) {
        self.heard.lock().unwrap().push((event.pos, event.chance));
        event.chance = *self.answer.lock().unwrap();
    }
}

/// The tinted falling leaves `picks` display tick picks of the block at `pos` ask for.
fn falling_leaves(game: &crate::game::Game<'_>, pos: [i32; 3], picks: u32) -> usize {
    let mut engine = ParticleEngine::new(
        &horizon_assets::resource_source::ResourceSource::directory(game.options.resources.clone()),
        &Default::default(),
        &Default::default(),
    );
    engine.seed_randoms(5, 9, 0);
    engine.camera = [2.5, 64.0, 2.5];
    engine.created_requests = Some(Vec::new());
    let ctx = AnimateContext {
        enchant_power: &game.ambience.enchant_power,
        world: &game.world,
        facts: game.res.facts(),
        collision: game.res.collision(),
        biomes: game.res.biomes(),
        registry: game.pack.assets.registry,
        raining_at: &|_| false,
        height_no_leaves: &|_| 0,
        firefly_bush_sounds: false,
        creaking_active: false,
        sky_darken: 0,
        marker: None,
        model_offset: &|_, _, _| None,
        gateway_particles: &|_, _| 0,
        thundering: false,
        ultrawarm: false,
        loop_context: Some(&game.loop_context),
    };
    // A test game draws nothing, so it loads no display tick tables: load them here.
    let tables = AnimateTables::load(&game.options.resources, game.pack.assets.registry).unwrap();
    animate_scene(&tables, &mut engine, &ctx, &[pos], picks);
    engine
        .created_requests
        .take()
        .unwrap()
        .iter()
        .filter(|(options, ..)| options.ty == ParticleType::TintedLeaves)
        .count()
}

#[test]
#[ignore = "daily"]
fn a_mod_sets_the_falling_leaf_chance_of_each_leaves_pick() {
    let leaves = Leaves::default();
    let mods: mod_api::Mods = vec![ModEntry::new("leaves", Box::new(leaves.clone()))].into();
    crate::entry::install_client_hooks();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            // The mod sees the leaves as API block states.
            crate::game::api_values::resolve_block_definitions(game.pack.assets.registry).unwrap();
            game.world
                .chunks
                .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
            let oak = game.pack.assets.registry;
            let oak = oak.default_state("minecraft:oak_leaves").unwrap();
            game.world.set(2, 64, 2, oak).unwrap();
            // Every pick drops a leaf at chance 1 (air below), none at 0.
            *leaves.answer.lock().unwrap() = 1.0;
            assert_eq!(falling_leaves(game, [2, 64, 2], 50), 50);
            *leaves.answer.lock().unwrap() = 0.0;
            assert_eq!(falling_leaves(game, [2, 64, 2], 50), 0);
            // Asked once a pick, with oak's own chance.
            let heard = leaves.heard.lock().unwrap();
            assert_eq!(heard.len(), 100);
            assert!(
                heard
                    .iter()
                    .all(|&(pos, chance)| pos == BlockPos::new(2, 64, 2) && chance == 0.01)
            );
        });
    });
}
