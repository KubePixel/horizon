//! The block parts the extension partials needed engine plumbing for: `is_burning` for vehicles,
//! `on_caught_fire` where fire is placed or TNT is lit, `can_entity_destroy` at a mob's break,
//! `map_color` / `map_color_at`, `block_relocatable` for pistons, and the explosion resistance of a
//! fluid's block.
use super::native_entity_refs::tests::with_game;
use horizon_core::{geometry::Direction, position::BlockPos};
use mod_api::{
    BlockPart, CanEntityDestroyEvent, ExplosionResistanceEvent, Hooks, Host, IsBurningEvent,
    LevelHost, MapColorAtEvent, MapColorEvent, OnCaughtFireEvent, Registrar,
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

static PURE_ASKS: AtomicUsize = AtomicUsize::new(0);
static CAUGHT: Mutex<Vec<(BlockPos, Direction)>> = Mutex::new(Vec::new());

struct Burns(bool);
#[mod_api::horizon_part]
impl BlockPart for Burns {
    fn is_burning(&self, _: &dyn mod_api::LoopContext, event: &mut IsBurningEvent) {
        event.burning = self.0;
    }
}
struct Notes;
#[mod_api::horizon_part]
impl BlockPart for Notes {
    fn on_caught_fire(&self, _: &mut dyn mod_api::LevelWriteHost, event: &mut OnCaughtFireEvent) {
        CAUGHT.lock().unwrap().push((event.pos, event.face));
    }
}
struct Refuses;
#[mod_api::horizon_part]
impl BlockPart for Refuses {
    fn can_entity_destroy(&self, _: &dyn Host, _: &mut CanEntityDestroyEvent) -> Option<bool> {
        Some(false)
    }
    fn block_relocatable_in_level(
        &self,
        _: &dyn LevelHost,
        event: &mut mod_api::BlockRelocatableInLevelEvent,
    ) {
        event.relocatable = false;
    }
}
struct Tough;
#[mod_api::horizon_part]
impl BlockPart for Tough {
    fn explosion_resistance(
        &self,
        _: &dyn LevelHost,
        _: &mut ExplosionResistanceEvent<'_>,
    ) -> Option<f32> {
        Some(500.0)
    }
}
/// Positional: color 20 at x = 1 only.
struct Here;
#[mod_api::horizon_part]
impl BlockPart for Here {
    fn map_color_at(&self, _: &dyn Host, event: &mut MapColorAtEvent) -> Option<u8> {
        (event.pos.x == 1).then_some(20)
    }
}
/// Pure: color 7, counted.
struct Pure;
#[mod_api::horizon_part]
impl BlockPart for Pure {
    fn map_color(&self, _: &mut MapColorEvent) -> Option<u8> {
        PURE_ASKS.fetch_add(1, Ordering::Relaxed);
        Some(7)
    }
}

struct Register;
#[mod_api::__subscriptions]
impl Hooks for Register {
    fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let key = r.block_key("minecraft:netherrack");
        r.block_part(key, Burns(true));
        let key = r.block_key("minecraft:fire");
        r.block_part(key, Burns(false));
        let key = r.block_key("minecraft:oak_planks");
        r.block_part(key, Notes);
        let key = r.block_key("minecraft:stone");
        r.block_part(key, Refuses);
        let key = r.block_key("minecraft:lava");
        r.block_part(key, Tough);
        let key = r.block_key("minecraft:grass_block");
        r.block_part(key, Here);
        let key = r.block_key("minecraft:dirt");
        r.block_part(key, Pure);
    }
}

#[test]
#[ignore = "daily"]
fn block_parts_reach_vehicles_fire_mobs_maps_pistons_and_fluids() {
    crate::game::in_own_process(
        "game::extension_plumbing_tests::block_parts_reach_vehicles_fire_mobs_maps_pistons_and_fluids",
        || {
            let mods: mod_api::Mods =
                vec![mod_api::ModEntry::new("plumbing", Box::new(Register))].into();
            mod_platform::testing::with_mods(mods.clone(), || {
                crate::game::api_values::install_parts(&mods).unwrap();
                with_game(|game| {
                    game.options.dedicated = Some(Vec::new());
                    game.world
                        .chunks
                        .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
                    game.block_ticks
                        .add_empty_chunk(horizon_core::position::ChunkPos::new(0, 0))
                        .unwrap();
                    let registry = game.pack.assets.registry;
                    let state = |name: &str| registry.default_state(name).unwrap();
                    let at = |x, y, z| BlockPos::new(x, y, z);

                    // Vehicles ask the block part for their fire contact.
                    game.world
                        .set(5, 64, 5, state("minecraft:netherrack"))
                        .unwrap();
                    game.world.set(6, 64, 5, state("minecraft:fire")).unwrap();
                    game.world
                        .set(7, 64, 5, state("minecraft:soul_fire"))
                        .unwrap();
                    assert_eq!(game.fire_damage_at(1, [5, 64, 5]), Some(1.0));
                    assert_eq!(game.fire_damage_at(1, [6, 64, 5]), None);
                    assert_eq!(game.fire_damage_at(1, [7, 64, 5]), Some(2.0));

                    // Fire placed at a cell lights the flammable neighbours; lit TNT tells its parts.
                    game.world
                        .set(9, 64, 9, state("minecraft:oak_planks"))
                        .unwrap();
                    game.native_fire_placed(at(9, 65, 9));
                    assert_eq!(
                        std::mem::take(&mut *CAUGHT.lock().unwrap()),
                        [(at(9, 64, 9), Direction::Up)]
                    );
                    game.native_tnt_caught_fire(at(9, 64, 9), Direction::East);
                    assert_eq!(
                        std::mem::take(&mut *CAUGHT.lock().unwrap()),
                        [(at(9, 64, 9), Direction::East)]
                    );

                    // A mob's block break asks `can_entity_destroy`.
                    game.world.set(3, 64, 3, state("minecraft:stone")).unwrap();
                    game.world.set(4, 64, 3, state("minecraft:sand")).unwrap();
                    assert!(!game.mob_may_destroy(77, [3, 64, 3]));
                    assert!(game.mob_may_destroy(77, [4, 64, 3]));

                    // Map colors: positional first, pure once a state.
                    let mut per_state = std::collections::HashMap::new();
                    let grass = state("minecraft:grass_block");
                    let dirt = state("minecraft:dirt");
                    assert_eq!(
                        game.part_map_color(at(1, 64, 0), grass, 1, &mut per_state),
                        20
                    );
                    assert_eq!(
                        game.part_map_color(at(2, 64, 0), grass, 1, &mut per_state),
                        1
                    );
                    for x in 0..5 {
                        assert_eq!(
                            game.part_map_color(at(x, 64, 0), dirt, 10, &mut per_state),
                            7
                        );
                    }
                    assert_eq!(PURE_ASKS.load(Ordering::Relaxed), 1);
                    let stone = state("minecraft:stone");
                    assert_eq!(
                        game.part_map_color(at(0, 64, 0), stone, 11, &mut per_state),
                        11
                    );

                    // A fluid block's part answers its explosion resistance.
                    let start =
                        mod_api::ExplosionStart::from(mod_api::__private::built::ExplosionStart {
                            dimension: "minecraft:overworld",
                            center: [0.5, 65.5, 0.5],
                            radius: 4.0,
                            fire: false,
                            interaction: mod_api::BlockInteraction::Destroy,
                            damage_type: "minecraft:explosion",
                            source: None,
                            owner: None,
                        });
                    assert_eq!(
                        game.part_explosion_resistance([2, 65, 3], state("minecraft:lava"), &start),
                        Some(500.0)
                    );

                    // A piston refuses to push a block whose part keeps it in place.
                    let piston = registry
                        .resolve(&{
                            let mut s = registry
                                .state(state("minecraft:sticky_piston"))
                                .cloned()
                                .unwrap();
                            s.properties.insert("facing".into(), "east".into());
                            s
                        })
                        .unwrap();
                    let push = |game: &mut super::Game<'_>, block: &str| {
                        game.world.set(10, 64, 12, piston).unwrap();
                        game.world
                            .set(9, 64, 12, state("minecraft:redstone_block"))
                            .unwrap();
                        game.world.set(11, 64, 12, state(block)).unwrap();
                        game.world.set(12, 64, 12, state("minecraft:air")).unwrap();
                        game.with_level(|b, level, ticks| {
                            b.client_block_event(
                                level,
                                ticks,
                                at(10, 64, 12),
                                0,
                                Direction::East as i32,
                            )
                        });
                        game.block_ticks.moving_pistons.is_empty()
                    };
                    assert!(!push(game, "minecraft:dirt"), "dirt moves");
                    game.block_ticks.moving_pistons.clear();
                    assert!(push(game, "minecraft:stone"), "stone stays");
                });
            });
        },
    );
}
