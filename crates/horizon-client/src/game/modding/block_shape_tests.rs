#![cfg(test)]
//! A block part's `block_shape`: asked at the tick's end for a written block and its neighbours,
//! kept per cell, read by collision, the outline and the level host.
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::chunk::Chunk;
use horizon_core::geometry::{Aabb, Vec3};
use mod_api::{
    BlockPart, BlockShape, BlockShapeEvent, Hooks, LevelSide, Registrar, RegistrationContext,
};
use std::sync::Arc;

const BAD: &str = "minecraft:cobblestone";
const SHAPED: &str = "minecraft:stone_bricks";

/// Half a block high, or a full block when the same block is stacked on it.
struct Bend;
#[mod_api::horizon_part]
impl BlockPart for Bend {
    fn block_shape(&self, level: LevelSide<'_>, event: &mut BlockShapeEvent) -> Option<BlockShape> {
        let above = [event.pos.x, event.pos.y + 1, event.pos.z];
        let (LevelSide::Server(level) | LevelSide::Client(level)) = level;
        let stacked = level
            .block_state(above)
            .is_some_and(|s| s.block() == event.state.block());
        let top = if stacked { 1.0 } else { 0.5 };
        let mut shape = BlockShape::default();
        shape.outline = vec![[0.0, 0.0, 0.0, 1.0, top, 1.0]];
        Some(shape)
    }
}
/// A box outside its cell: refused.
struct Overreach;
#[mod_api::horizon_part]
impl BlockPart for Overreach {
    fn block_shape(&self, _: LevelSide<'_>, _: &mut BlockShapeEvent) -> Option<BlockShape> {
        let mut shape = BlockShape::default();
        shape.outline = vec![[0.0, 0.0, 0.0, 1.0, 2.0, 1.0]];
        Some(shape)
    }
}
struct Mod;
#[mod_api::__subscriptions]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let shaped = r.block_key(SHAPED);
        r.block_part(shaped, Bend);
        let bad = r.block_key(BAD);
        r.block_part(bad, Overreach);
    }
}

/// Where a 0.5-wide box dropped from y 70 comes to rest above the cell `[1, 64, 1]`.
fn rest_height(game: &crate::game::Game<'_>) -> f64 {
    let bounds = Aabb::new(Vec3::new(1.25, 70.0, 1.25), Vec3::new(1.75, 71.8, 1.75));
    let mut scene = horizon_client::collisions::SceneCollisions {
        world: &game.world,
        binding: game.collision,
        subject: None,
    };
    let moved = scene
        .resolve(bounds, Vec3::new(0.0, -10.0, 0.0), 0.0, false)
        .unwrap();
    70.0 + moved.y
}

#[test]
#[ignore = "daily"]
fn a_part_shapes_its_cell_from_the_blocks_around_it() {
    let mods: mod_api::Mods =
        vec![mod_api::ModEntry::new("block_shape_probe", Box::new(Mod))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            game.options.dedicated = Some(Vec::new());
            game.world
                .chunks
                .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
            game.refresh_render_visibility();
            assert!(
                !game.world.shape_states.is_empty(),
                "the states that listen were found"
            );
            let registry = game.pack.assets.registry;
            let shaped = registry.default_state(SHAPED).unwrap();
            let bad = registry.default_state(BAD).unwrap();
            let level = game.level("minecraft:overworld").unwrap();

            // Written, it is asked at the tick's end; collision and the outline read the answer.
            game.world.set(1, 64, 1, shaped).unwrap();
            assert!(
                game.world.shape_overrides.is_empty(),
                "nothing is asked before the tick's end"
            );
            game.flush_shape_requests();
            assert!(
                (rest_height(game) - 64.5).abs() < 1e-6,
                "{}",
                rest_height(game)
            );
            assert_eq!(
                game.level_block_shape(level, shaped, [1, 64, 1], mod_api::BlockShapeKind::Outline),
                Some(vec![[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]])
            );

            // A neighbour changing asks again: the same block stacked above makes it full.
            game.world.set(1, 65, 1, shaped).unwrap();
            game.flush_shape_requests();
            // The upper block is half height (nothing above it): the box rests on its top.
            assert!(
                (rest_height(game) - 65.5).abs() < 1e-6,
                "{}",
                rest_height(game)
            );
            let lower = game.world.shape_overrides.get(&[1, 64, 1]).unwrap();
            assert_eq!(lower.outline, vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]);

            // Breaking the neighbour restores the half block; breaking the block drops its cell.
            game.world.set(1, 65, 1, game.world.air).unwrap();
            game.flush_shape_requests();
            assert!((rest_height(game) - 64.5).abs() < 1e-6);
            game.world.set(1, 64, 1, game.world.air).unwrap();
            game.flush_shape_requests();
            assert!(game.world.shape_overrides.is_empty());

            // A box outside its cell is refused for the declared shape.
            game.world.set(3, 64, 3, bad).unwrap();
            game.flush_shape_requests();
            assert!(game.world.shape_overrides.is_empty());
        });
    });
}
