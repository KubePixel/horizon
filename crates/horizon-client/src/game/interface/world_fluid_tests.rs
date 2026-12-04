//! A mod's world fluid in a real game: its bucket places it, it flows by its own rules and its
//! part's, a bucket collects it and a save keeps it, while water beside it stays vanilla's.
use super::native_entity_refs::tests::{run_fresh_cases, with_game_at};
use horizon_client::chunk::Chunk;
use horizon_core::position::BlockPos;
use horizon_world::{chunk::BlockState, fluid::FluidKind, registry::BlockStateId};
use mod_api::WorldFluid;
use mod_api::{FluidPart, FluidRulesEvent, Hooks, LevelHost, ModEntry, Registrar};
use std::sync::Arc;

const THICK_ROW: i32 = 8;
/// One row of the world where its part lets the fluid make a source whatever the file says.
const SOURCE_ROW: i32 = 14;

/// Loses twice as much in one row of the world, whatever the fluid declares.
struct Thick;
#[mod_api::horizon_part]
impl FluidPart for Thick {
    fn fluid_rules(&self, _: &dyn LevelHost, event: &mut FluidRulesEvent<'_>) {
        assert_eq!(event.fluid, "oily:oil");
        if event.pos.z == THICK_ROW {
            event.drop_off *= 2;
        }
        if event.pos.z == SOURCE_ROW {
            event.converts_to_source = true;
        }
    }
}

/// A cow's part lets it swim in oil, which does not declare `can_swim`.
struct CowSwims;
#[mod_api::horizon_part]
impl mod_api::EntityPart for CowSwims {
    fn entity_can_swim_in_fluid(
        &self,
        _: &dyn mod_api::LoopContext,
        event: &mut mod_api::EntityCanSwimInFluidEvent<'_>,
    ) {
        if event.fluid == "oily:oil" {
            event.can_swim = true;
        }
    }
}

struct Oily;
#[mod_api::__subscriptions]
impl Hooks for Oily {
    fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let mut fluid = WorldFluid::default();
        fluid.drop_off = 2;
        fluid.explosion_resistance = 3.0;
        fluid.bucket_fill_sound = Some("oily:item.oil.fill".into());
        fluid.bucket_empty_sound = Some("oily:item.oil.empty".into());
        r.declare_world_fluid("oil", fluid);
        let mut brine = WorldFluid::default();
        brine.light_level = 5;
        brine.density = 1200;
        brine.temperature = 280;
        brine.viscosity = 2000;
        brine.motion_scale = 0.03;
        brine.fall_distance_modifier = 0.0;
        brine.can_push_entity = true;
        brine.can_swim = true;
        brine.can_drown = true;
        brine.can_extinguish = true;
        brine.can_hydrate = true;
        brine.supports_boating = true;
        brine.swim_sound = Some("oily:fluid.brine.swim".into());
        brine.splash_sound = Some("oily:fluid.brine.splash".into());
        brine.path_type = Some("lava".into());
        r.declare_world_fluid("brine", brine);
        r.fluid_part("oily:oil", Thick);
        r.entity_part("minecraft:cow", CowSwims);
    }
}

#[test]
#[ignore = "daily"]
fn a_mods_fluid_is_placed_flows_is_collected_and_saved() {
    if run_fresh_cases(
        "game::world_fluid_tests::a_mods_fluid_is_placed_flows_is_collected_and_saved",
        "HORIZON_WORLD_FLUID_CHILD",
        &["valid"],
    ) {
        return;
    }
    let mods: mod_api::Mods = vec![ModEntry::new("oily", Box::new(Oily))].into();
    mod_platform::__private::install(mods.clone());
    crate::game::api_values::install_parts(&mods).unwrap();
    {
        let base = std::path::PathBuf::from(std::env::var_os("HORIZON_TEST_RESOURCES").unwrap());
        let root = super::mods::content_root(&base, &Default::default())
            .unwrap()
            .prepared()
            .to_path_buf();
        with_game_at(root, |game| {
            game.options.dedicated = Some(Vec::new());
            // A floor wider than any spread looks: an edge would be a way down to flow to.
            for cx in -1..=1 {
                for cz in -1..=1 {
                    game.world
                        .chunks
                        .insert((cx, cz), Arc::new(Chunk::empty(cx, cz)));
                }
            }
            let registry = game.pack.assets.registry;
            let oil = registry.default_state("oily:oil").unwrap();
            let water = registry.default_state("minecraft:water").unwrap();
            let stone = registry.default_state("minecraft:stone").unwrap();
            let air = registry.default_state("minecraft:air").unwrap();
            let level = |name: &str, level: u8| {
                registry
                    .resolve(&BlockState {
                        name: name.into(),
                        properties: [("level".to_string(), level.to_string())].into(),
                    })
                    .unwrap()
            };
            for x in -16..32 {
                for z in -16..32 {
                    game.world.set(x, 63, z, stone).unwrap();
                }
            }
            let fluid_at = |game: &super::Game<'_>, x, z| {
                game.res.behaviours().fluid(game.world.block(x, 64, z))
            };

            // The block is a fluid of its own, in both forms, and water is still water.
            let behaviours = game.res.behaviours();
            assert_eq!(behaviours.fluid(oil).kind().name(), "oily:oil");
            assert!(behaviours.fluid(oil).is_source());
            let flowing: BlockStateId = level("oily:oil", 1);
            assert_eq!(behaviours.fluid(flowing).kind().name(), "oily:flowing_oil");
            assert_eq!(behaviours.fluid(flowing).amount(), 7);
            assert_eq!(behaviours.fluid(water).kind(), FluidKind::Water);
            assert!(!behaviours.fluid(oil).kind().same_family(FluidKind::Water));

            // A bucket's ray and the client's block facts see a source, not water or lava.
            let facts = game.res.facts();
            assert_eq!(facts.get(oil).fluid, horizon_client::blocks::Fluid::Modded);
            assert_eq!(facts.get(oil).fluid_level, 8);
            assert_eq!(facts.get(flowing).fluid_level, 7);
            assert_eq!(facts.get(water).fluid, horizon_client::blocks::Fluid::Water);
            // A blast reads the fluid's own resistance off its block, in both forms.
            assert_eq!(facts.get(oil).explosion_resistance, 3.0);
            assert_eq!(facts.get(flowing).explosion_resistance, 3.0);
            assert_eq!(facts.get(water).explosion_resistance, 100.0);

            // Its bucket places it.
            let (content, sound, _) =
                horizon_client::items::bucket_contents("oily:oil_bucket").unwrap();
            let at = BlockPos::new(4, 64, 4);
            // It empties with the sound its fluid declares, not water's.
            assert_eq!(sound, "oily:item.oil.empty");
            game.audio.capture = Some(Vec::new());
            let placed = game.with_level(|b, level, ticks| {
                b.bucket_empty(level, ticks, at, None, content, sound, false, false)
            });
            assert_eq!(placed, Some(at));
            game.process_level_events().unwrap();
            let played = game.audio.capture.take().unwrap();
            assert_eq!(
                played.iter().map(|p| &*p.event).collect::<Vec<_>>(),
                ["oily:item.oil.empty"]
            );
            assert_eq!(game.world.block(4, 64, 4), oil);

            // It flows by what it declares: 2 lost per block, where water loses 1.
            game.with_level(|b, level, ticks| b.scheduled_fluid_tick(level, ticks, at));
            let beside = fluid_at(game, 5, 4);
            assert_eq!(beside.kind().name(), "oily:flowing_oil");
            assert_eq!(beside.amount(), 6);
            game.world.set(4, 64, 12, water).unwrap();
            let pool = BlockPos::new(4, 64, 12);
            game.with_level(|b, level, ticks| b.scheduled_fluid_tick(level, ticks, pool));
            assert_eq!(fluid_at(game, 5, 12).kind(), FluidKind::FlowingWater);
            assert_eq!(fluid_at(game, 5, 12).amount(), 7);

            // Its part answers where it asks to: twice that in one row.
            game.world.set(4, 64, THICK_ROW, oil).unwrap();
            let thick = BlockPos::new(4, 64, THICK_ROW);
            game.with_level(|b, level, ticks| b.scheduled_fluid_tick(level, ticks, thick));
            assert_eq!(fluid_at(game, 5, THICK_ROW).amount(), 4);
            assert_eq!(fluid_at(game, 4, THICK_ROW + 1).amount(), 6);

            // Two sources make no third unless it declares so.
            game.world.set(9, 64, 2, oil).unwrap();
            game.world.set(11, 64, 2, oil).unwrap();
            game.world.set(10, 64, 2, flowing).unwrap();
            let between = BlockPos::new(10, 64, 2);
            game.with_level(|b, level, ticks| b.scheduled_fluid_tick(level, ticks, between));
            assert!(!fluid_at(game, 10, 2).is_source());

            // Its part answers `canConvertToSource` for one row: there two sources make a third.
            game.world.set(9, 64, SOURCE_ROW, oil).unwrap();
            game.world.set(11, 64, SOURCE_ROW, oil).unwrap();
            game.world.set(10, 64, SOURCE_ROW, flowing).unwrap();
            let row = BlockPos::new(10, 64, SOURCE_ROW);
            game.with_level(|b, level, ticks| b.scheduled_fluid_tick(level, ticks, row));
            assert!(fluid_at(game, 10, SOURCE_ROW).is_source());

            // A bucket collects a source, not what flows from it.
            let beside_pos = BlockPos::new(5, 64, 4);
            let none =
                game.with_level(|b, level, ticks| b.bucket_pickup(level, ticks, beside_pos, false));
            assert_eq!(none, None);
            game.audio.capture = Some(Vec::new());
            let filled =
                game.with_level(|b, level, ticks| b.bucket_pickup(level, ticks, at, false));
            assert_eq!(filled, Some("oily:oil_bucket"));
            game.process_level_events().unwrap();
            // The hand's pickup plays the filled bucket's fluid's sound.
            game.play_bucket_fill_sound_from(filled.unwrap(), [4.5, 64.5, 4.5], None);
            let played = game.audio.capture.take().unwrap();
            assert_eq!(
                played.iter().map(|p| &*p.event).collect::<Vec<_>>(),
                ["oily:item.oil.fill"]
            );
            assert_eq!(game.world.block(4, 64, 4), air);

            // A save keeps both forms, by name.
            game.world.set(1, 64, 1, oil).unwrap();
            game.world.set(2, 64, 1, flowing).unwrap();
            let biomes = game.res.biomes().clone();
            let chunk = game.world.chunks.get(&(0, 0)).unwrap();
            let saved = horizon_client::save::encode(chunk, registry, &biomes);
            let loaded = horizon_client::save::decode(&saved, registry, &biomes).unwrap();
            assert_eq!(loaded.block(1, 64, 1), oil);
            assert_eq!(loaded.block(2, 64, 1), flowing);
        });
    }
}

/// What a world fluid declares of `FluidType.Properties` reaches the host record, farmland and
/// boats; a fluid that declares none (oil) stays inert.
#[test]
#[ignore = "daily"]
fn a_mods_fluid_properties_reach_their_consumers() {
    use mod_api::{Host, HostFluidStates};
    if run_fresh_cases(
        "game::world_fluid_tests::a_mods_fluid_properties_reach_their_consumers",
        "HORIZON_WORLD_FLUID_PROPS_CHILD",
        &["valid"],
    ) {
        return;
    }
    let mods: mod_api::Mods = vec![ModEntry::new("oily", Box::new(Oily))].into();
    mod_platform::__private::install(mods.clone());
    crate::game::api_values::install_parts(&mods).unwrap();
    let base = std::path::PathBuf::from(std::env::var_os("HORIZON_TEST_RESOURCES").unwrap());
    let root = super::mods::content_root(&base, &Default::default())
        .unwrap()
        .prepared()
        .to_path_buf();
    with_game_at(root, |game| {
        game.options.dedicated = Some(Vec::new());
        for cx in -1..=1 {
            for cz in -1..=1 {
                game.world
                    .chunks
                    .insert((cx, cz), Arc::new(Chunk::empty(cx, cz)));
            }
        }
        let registry = game.pack.assets.registry;
        let stone = registry.default_state("minecraft:stone").unwrap();
        let brine = registry.default_state("oily:brine").unwrap();
        let oil = registry.default_state("oily:oil").unwrap();
        for x in -16..32 {
            for z in -16..32 {
                game.world.set(x, 63, z, stone).unwrap();
            }
        }

        // The host record carries what the file declared; oil declared nothing.
        let host: &dyn Host = game;
        let read = |id: &str| {
            host.fluid_states()
                .type_properties(host.fluid_key(id).unwrap())
                .unwrap()
        };
        for id in ["oily:brine", "oily:flowing_brine"] {
            let p = read(id);
            assert_eq!(p.light_level, 5);
            assert_eq!((p.density, p.temperature, p.viscosity), (1200, 280, 2000));
            assert_eq!(p.motion_scale, 0.03);
            assert_eq!(p.fall_distance_modifier, 0.0);
            assert!(p.can_push_entity && p.can_swim && p.can_drown);
            assert!(p.can_extinguish && p.can_hydrate && p.supports_boating);
        }
        let inert = read("oily:oil");
        assert_eq!((inert.density, inert.motion_scale), (1000, 0.014));
        assert_eq!(inert.fall_distance_modifier, 1.0);
        assert!(!inert.can_push_entity && !inert.can_swim && !inert.can_hydrate);
        assert!(!inert.supports_boating && !inert.can_extinguish && !inert.can_drown);

        // Farmland within four blocks of a hydrating fluid turns moist; oil leaves it drying.
        let farmland = |moisture: &str| {
            registry
                .resolve(&BlockState {
                    name: "minecraft:farmland".into(),
                    properties: [("moisture".to_string(), moisture.to_string())].into(),
                })
                .unwrap()
        };
        for (z, fluid, expected) in [(4, brine, "7"), (12, oil, "2")] {
            game.world.set(4, 64, z, farmland("3")).unwrap();
            game.world.set(7, 64, z, fluid).unwrap();
            let at = BlockPos::new(4, 64, z);
            game.with_level(|b, level, ticks| b.random_tick(level, ticks, at));
            assert_eq!(game.world.block(4, 64, z), farmland(expected), "{z}");
        }

        // A boat's water scan reads a boating fluid's surface and ignores one that does not boat.
        game.world.set(20, 64, 20, oil).unwrap();
        game.world.set(22, 64, 20, brine).unwrap();
        assert_eq!(game.boat_fluid_height(20, 64, 20), None);
        assert_eq!(game.boat_fluid_height(22, 64, 20).map(|(_, source)| source), Some(true));
    });
}

/// A pool of `block` three deep, from `(x, 64, z)` to `(x + 2, 66, z + 2)`.
fn pool(game: &mut super::Game<'_>, block: BlockStateId, x: i32, z: i32) {
    for dx in 0..3 {
        for dy in 0..3 {
            for dz in 0..3 {
                game.world.set(x + dx, 64 + dy, z + dz, block).unwrap();
            }
        }
    }
}

/// A game with the oily mod, a stone floor and the chunks around it, for `body`.
fn with_oily(name: &str, flag: &str, body: impl FnOnce(&mut super::Game<'_>)) {
    with_oily_role(
        crate::game::execution_role::ExecutionRole::IntegratedServer,
        name,
        flag,
        body,
    )
}

/// [`with_oily`] for a game of `role`.
fn with_oily_role(
    role: crate::game::execution_role::ExecutionRole,
    name: &str,
    flag: &str,
    body: impl FnOnce(&mut super::Game<'_>),
) {
    use crate::game::native_entity_refs::tests::with_game_role;
    if run_fresh_cases(name, flag, &["valid"]) {
        return;
    }
    let mods: mod_api::Mods = vec![ModEntry::new("oily", Box::new(Oily))].into();
    mod_platform::__private::install(mods.clone());
    crate::game::api_values::install_parts(&mods).unwrap();
    let base = std::path::PathBuf::from(std::env::var_os("HORIZON_TEST_RESOURCES").unwrap());
    let root = super::mods::content_root(&base, &Default::default())
        .unwrap()
        .prepared()
        .to_path_buf();
    with_game_role(root, role, |game| {
        if !role.is_client() {
            game.options.dedicated = Some(Vec::new());
        }
        for cx in -1..=1 {
            for cz in -1..=1 {
                game.world
                    .chunks
                    .insert((cx, cz), Arc::new(Chunk::empty(cx, cz)));
            }
        }
        let stone = game
            .pack
            .assets
            .registry
            .default_state("minecraft:stone")
            .unwrap();
        for x in -16..32 {
            for z in -16..32 {
                game.world.set(x, 63, z, stone).unwrap();
            }
        }
        body(game)
    });
}

/// A brine block `level` deep in its flowing form.
fn brine_level(game: &super::Game<'_>, level: u8) -> BlockStateId {
    game.pack
        .assets
        .registry
        .resolve(&BlockState {
            name: "oily:brine".into(),
            properties: [("level".to_string(), level.to_string())].into(),
        })
        .unwrap()
}

/// What a player does in brine (which declares the properties) and in oil (which declares none):
/// fire, fall, air, swimming, current and sounds.
#[test]
#[ignore = "daily"]
fn a_mods_fluid_properties_change_what_a_player_does() {
    use horizon_client::motion::{MotionEvent, MotionWorld, PlayerMotion};
    use horizon_core::geometry::Vec3;
    with_oily(
        "game::world_fluid_tests::a_mods_fluid_properties_change_what_a_player_does",
        "HORIZON_WORLD_FLUID_PLAYER_CHILD",
        |game| {
            let registry = game.pack.assets.registry;
            let brine = registry.default_state("oily:brine").unwrap();
            let oil = registry.default_state("oily:oil").unwrap();
            pool(game, brine, 4, 4);
            pool(game, oil, 12, 4);
            // A current: a source with a lower flowing block beside it.
            let flowing = brine_level(game, 2);
            game.world.set(20, 64, 4, brine).unwrap();
            game.world.set(21, 64, 4, flowing).unwrap();
            // Each run: a player at `at`, set up, ticked `ticks` times, then looked at.
            let run = |game: &mut super::Game<'_>,
                       at: Vec3,
                       ticks: usize,
                       setup: &dyn Fn(&mut PlayerMotion),
                       check: &dyn Fn(&mut MotionWorld<'_, '_, '_>)| {
                let mut player = PlayerMotion::new(game.motion, at).unwrap();
                setup(&mut player);
                let mut world = MotionWorld {
                    entities: &[],
                    player: &mut player,
                    scene: &mut game.world,
                    assets: &game.pack.assets,
                    collision_binding: game.collision,
                    resources: game.motion,
                    health: &game.health_resources,
                    tag_items: Some(game.res.items()),
                    loop_context: &game.loop_context,
                    damage_hooks: &game.damage_hooks,
                    block_registries: Some(&game.ui.registries),
                };
                for _ in 0..ticks {
                    world.fluid_base_tick().unwrap();
                }
                check(&mut world);
            };
            let in_brine = Vec3::new(5.5, 64.0, 5.5);
            let in_oil = Vec3::new(13.5, 64.0, 5.5);

            // can_extinguish puts out a burning player; oil leaves it burning.
            run(game, in_brine, 1, &|p| p.fire_ticks = 100, &|w| {
                assert!(w.player.fire_ticks <= 0, "brine extinguishes");
            });
            run(game, in_oil, 1, &|p| p.fire_ticks = 100, &|w| {
                assert!(w.player.fire_ticks > 0, "oil does not");
            });

            // fall_distance_modifier 0 resets a fall; oil's 1 leaves it.
            run(game, in_brine, 2, &|p| p.fall_distance = 8.0, &|w| {
                assert_eq!(w.player.fall_distance, 0.0);
            });
            run(game, in_oil, 2, &|p| p.fall_distance = 8.0, &|w| {
                assert_eq!(w.player.fall_distance, 8.0);
            });

            // can_drown: air runs out with the eyes inside.
            for (at, drowns) in [(in_brine, true), (in_oil, false)] {
                run(game, at, 1, &|p| p.air = 300, &|w| {
                    w.tick_environment_damage().unwrap();
                    assert_eq!(w.player.air < 300, drowns, "{at:?}");
                });
            }

            // can_swim: a sprinting player swims in brine, not in oil.
            for (at, swims) in [(in_brine, true), (in_oil, false)] {
                run(game, at, 3, &|p| p.sprinting = true, &|w| {
                    assert_eq!(w.player.swimming, swims, "{at:?}");
                });
            }

            // can_push_entity: the flowing block's current moves a player in it.
            run(game, Vec3::new(21.5, 64.0, 4.5), 1, &|_| {}, &|w| {
                let v = w.player.velocity;
                assert!(v.x.abs() + v.z.abs() > 0.0, "brine's current pushes: {v:?}");
            });

            // swim_sound and splash_sound: a player stepping into brine splashes, and strokes in
            // it swim with the fluid's sound.
            run(game, Vec3::new(1.5, 64.0, 5.5), 1, &|_| {}, &|w| {
                w.player.events.clear();
                w.player.position = in_brine;
                w.fluid_base_tick().unwrap();
                assert!(
                    w.player.events.iter().any(|e| matches!(
                        e,
                        MotionEvent::ModSplash {
                            sound: "oily:fluid.brine.splash",
                            ..
                        }
                    )),
                    "{:?}",
                    w.player.events
                );
                w.player.events.clear();
                horizon_world::movement_emission::MovementEmissionWorld::water_swim_sound(w)
                    .unwrap();
                assert!(matches!(
                    w.player.events[..],
                    [MotionEvent::ModSwim {
                        sound: "oily:fluid.brine.swim",
                        ..
                    }]
                ));
            });
        },
    );
}

/// What a mob does in brine and in oil: fire, fall, air, swimming as in water, sounds, paths.
#[test]
#[ignore = "daily"]
fn a_mods_fluid_properties_change_what_a_mob_does() {
    use horizon_client::mobs::{Mob, path::PathType};
    use horizon_core::geometry::Vec3;
    with_oily(
        "game::world_fluid_tests::a_mods_fluid_properties_change_what_a_mob_does",
        "HORIZON_WORLD_FLUID_MOB_CHILD",
        |game| {
            let registry = game.pack.assets.registry;
            let brine = registry.default_state("oily:brine").unwrap();
            let oil = registry.default_state("oily:oil").unwrap();
            let water = registry.default_state("minecraft:water").unwrap();
            pool(game, brine, 4, 4);
            pool(game, oil, 12, 4);
            pool(game, water, 20, 4);
            let flowing = brine_level(game, 2);
            game.world.set(28, 64, 4, brine).unwrap();
            game.world.set(29, 64, 4, flowing).unwrap();
            let kind = game.res.mob_types().get("minecraft:pig").unwrap().clone();
            let mut next_id = 100;
            // A pig at `(x, 64, z)`, set up by `setup`, ticked `ticks` times.
            let mut run = |game: &mut super::Game<'_>,
                           x: f64,
                           z: f64,
                           ticks: usize,
                           setup: &dyn Fn(&mut Mob)|
             -> Mob {
                next_id += 1;
                let mut pig = Mob::new(next_id, kind.clone(), Vec3::new(x, 64.0, z), 0.0);
                setup(&mut pig);
                game.mobs.push(pig);
                for _ in 0..ticks {
                    game.tick_creature_entities().unwrap();
                }
                let at = game.mobs.iter().position(|m| m.id == next_id).unwrap();
                let pig = game.mobs[at].clone();
                game.mobs.retain(|m| m.id != next_id);
                pig
            };

            // can_extinguish.
            assert!(run(game, 5.5, 5.5, 1, &|m| m.fire_ticks = 100).fire_ticks <= 0);
            assert!(run(game, 13.5, 5.5, 1, &|m| m.fire_ticks = 100).fire_ticks > 0);
            // fall_distance_modifier 0, mid-pool so that no landing resets it.
            let falling = |m: &mut Mob| {
                m.position.y = 65.5;
                m.fall_distance = 8.0;
            };
            assert!(run(game, 5.5, 5.5, 2, &falling).fall_distance < 1.0);
            assert!(run(game, 13.5, 5.5, 2, &falling).fall_distance >= 8.0);
            // can_drown, with the eyes inside.
            assert!(run(game, 5.5, 5.5, 3, &|m| m.air = 300).air < 300);
            assert_eq!(run(game, 13.5, 5.5, 3, &|m| m.air = 300).air, 300);

            // can_swim: a mob in brine moves as in water and floats where water floats; in oil it
            // moves as in air.
            let throw = |m: &mut Mob| m.velocity = Vec3::new(0.5, 0.0, 0.0);
            let wet = run(game, 21.5, 5.5, 1, &throw);
            let salty = run(game, 5.5, 5.5, 1, &throw);
            let oiled = run(game, 13.5, 5.5, 1, &throw);
            assert!(salty.fluids.modded.swims && salty.floats() && salty.is_in_liquid());
            assert!(!oiled.fluids.modded.swims && !oiled.is_in_liquid());
            assert!(
                (salty.velocity.x - wet.velocity.x).abs() < 1.0e-9,
                "{:?} {:?}",
                salty.velocity,
                wet.velocity
            );
            assert!(
                (oiled.velocity.x - wet.velocity.x).abs() > 0.05,
                "{:?} {:?}",
                oiled.velocity,
                wet.velocity
            );

            // can_push_entity.
            let pushed = run(game, 29.5, 4.5, 1, &|_| {});
            assert!(pushed.velocity.x.abs() + pushed.velocity.z.abs() > 0.0);

            // swim_sound and splash_sound.
            let salty = run(game, 5.5, 5.5, 1, &|_| {});
            assert_eq!(
                salty.fluids.modded.swim_sound,
                Some("oily:fluid.brine.swim")
            );
            game.audio.capture = Some(Vec::new());
            let dry = Mob::new(500, kind.clone(), Vec3::new(1.5, 64.0, 5.5), 0.0);
            game.mobs.push(dry);
            game.tick_creature_entities().unwrap();
            let at = game.mobs.iter().position(|m| m.id == 500).unwrap();
            game.mobs[at].position = Vec3::new(5.5, 64.0, 5.5);
            game.tick_creature_entities().unwrap();
            game.process_level_events().unwrap();
            let played = game.audio.capture.take().unwrap();
            assert!(
                played
                    .iter()
                    .any(|p| &*p.event == "oily:fluid.brine.splash"),
                "{:?}",
                played.iter().map(|p| &*p.event).collect::<Vec<_>>()
            );

            // path_type: brine's blocks are lava to a path finder; oil keeps the block's own.
            let data = game.res.mob_data();
            assert_eq!(data.path_type(brine), PathType::Lava);
            assert_ne!(data.path_type(oil), PathType::Lava);
        },
    );
}

/// `getFluidTypeHeight` and `getFirstEyeInFluidType` list a mod fluid beside water and lava.
#[test]
#[ignore = "daily"]
fn entities_in_a_mods_fluid_read_it_from_the_fluid_queries() {
    use horizon_client::mobs::Mob;
    use horizon_core::geometry::Vec3;
    with_oily(
        "game::world_fluid_tests::entities_in_a_mods_fluid_read_it_from_the_fluid_queries",
        "HORIZON_WORLD_FLUID_QUERY_CHILD",
        |game| {
            let brine = game.pack.assets.registry.default_state("oily:brine").unwrap();
            pool(game, brine, 4, 4);
            let kind = game.res.mob_types().get("minecraft:pig").unwrap().clone();
            game.mobs
                .push(Mob::new(300, kind.clone(), Vec3::new(5.5, 64.0, 5.5), 0.0));
            game.mobs
                .push(Mob::new(301, kind, Vec3::new(1.5, 64.0, 5.5), 0.0));
            game.tick_creature_entities().unwrap();
            let wet = game.entity(300).unwrap();
            let heights = game.entity_fluid_heights(wet).unwrap();
            assert_eq!(heights.len(), 1, "{heights:?}");
            assert_eq!(heights[0].0, "oily:brine");
            assert!(heights[0].1 > 0.5);
            let dry = game.entity(301).unwrap();
            assert!(game.entity_fluid_heights(dry).unwrap().is_empty());
            assert_eq!(game.entity_eye_fluid(dry), Some(None));
        },
    );
}

/// The sounds of `bucket` kind played while `act` runs.
fn bucket_sounds(game: &mut super::Game<'_>, act: impl FnOnce(&mut super::Game<'_>)) -> Vec<String> {
    game.audio.capture = Some(Vec::new());
    act(game);
    game.audio
        .capture
        .take()
        .unwrap()
        .iter()
        .map(|p| p.event.to_string())
        .filter(|e| e.contains("bucket") || e.contains(".oil."))
        .collect()
}

/// A multiplayer client's own predicted bucket pickup plays the fluid's fill sound: the mod
/// fluid's `bucket_fill_sound`, water's and lava's own for the vanilla ones.
#[test]
#[ignore = "daily"]
fn a_predicted_bucket_pickup_plays_the_fluids_fill_sound() {
    use super::Hit;
    with_oily_role(
        crate::game::execution_role::ExecutionRole::Client,
        "game::world_fluid_tests::a_predicted_bucket_pickup_plays_the_fluids_fill_sound",
        "HORIZON_WORLD_FLUID_PREDICT_CHILD",
        |game| {
            let registry = game.pack.assets.registry;
            let blocks = [
                ("oily:oil", "oily:item.oil.fill"),
                ("minecraft:water", "minecraft:item.bucket.fill"),
                ("minecraft:lava", "minecraft:item.bucket.fill_lava"),
            ];
            for (i, (name, sound)) in blocks.into_iter().enumerate() {
                let at = [4 + 2 * i as i32, 64, 4];
                let state = registry.default_state(name).unwrap();
                game.world.set(at[0], at[1], at[2], state).unwrap();
                game.forced_hit = Some(Hit {
                    pos: at,
                    face: [0, 1, 0],
                    point: [f64::from(at[0]) + 0.5, 65.0, 4.5],
                    inside: false,
                });
                let stack = horizon_client::items::ItemStack::new("minecraft:bucket", 1);
                let (picked, _, sounds) = game.remote_use_bucket_body(&stack);
                assert!(picked, "{name}");
                let heard: Vec<_> = sounds.iter().map(|s| s.1.to_string()).collect();
                assert_eq!(heard, [sound], "{name}");
            }
        },
    );
}

/// A dispenser filling an empty bucket plays the fluid's fill sound, and emptying one its empty
/// sound: the mod fluid's, water's and lava's own for the vanilla ones.
#[test]
#[ignore = "daily"]
fn a_dispenser_filling_or_emptying_a_bucket_plays_the_fluids_sound() {
    use horizon_client::items::ItemStack;
    use horizon_core::geometry::Direction;
    with_oily(
        "game::world_fluid_tests::a_dispenser_filling_or_emptying_a_bucket_plays_the_fluids_sound",
        "HORIZON_WORLD_FLUID_DISPENSE_CHILD",
        |game| {
            game.native_lifecycle
                .begin_open(mod_api::Authority::IntegratedServer);
            let registry = game.pack.assets.registry;
            let level = game.level("minecraft:overworld").unwrap();
            let base = registry.default_state("minecraft:dispenser").unwrap();
            let dispenser = game.with_props(base, &[("facing", "east")]).unwrap();
            assert_eq!(
                game.level_set_block(level, [10, 64, 10], dispenser, mod_api::BlockUpdateFlags::NONE),
                Ok(true)
            );
            let dispense = |game: &mut super::Game<'_>, stack: ItemStack| {
                game.dispense_item((10, 64, 10), Direction::East, stack).unwrap()
            };
            let cases = [
                ("oily:oil", "oily:oil_bucket", "oily:item.oil.fill", "oily:item.oil.empty"),
                (
                    "minecraft:water",
                    "minecraft:water_bucket",
                    "minecraft:item.bucket.fill",
                    "minecraft:item.bucket.empty",
                ),
                (
                    "minecraft:lava",
                    "minecraft:lava_bucket",
                    "minecraft:item.bucket.fill_lava",
                    "minecraft:item.bucket.empty_lava",
                ),
            ];
            for (fluid, full, fill, empty) in cases {
                let source = registry.default_state(fluid).unwrap();
                game.world.set(11, 64, 10, source).unwrap();
                let mut filled = None;
                let heard = bucket_sounds(game, |game| {
                    filled = dispense(game, ItemStack::new("minecraft:bucket", 1));
                });
                assert_eq!(filled.map(|s| s.item.to_string()).as_deref(), Some(full));
                assert_eq!(heard, [fill], "{fluid} fills");
                let heard = bucket_sounds(game, |game| {
                    dispense(game, ItemStack::new(full, 1));
                });
                assert_eq!(heard, [empty], "{fluid} empties");
            }
        },
    );
}

/// A part saying a mob swims in a mod fluid that does not declare `can_swim` makes it swim there
/// as in water; a mob with no such part does not.
#[test]
#[ignore = "daily"]
fn a_part_lets_a_mob_swim_in_a_mod_fluid_that_does_not_declare_it() {
    use horizon_client::mobs::Mob;
    use horizon_core::geometry::Vec3;
    with_oily(
        "game::world_fluid_tests::a_part_lets_a_mob_swim_in_a_mod_fluid_that_does_not_declare_it",
        "HORIZON_WORLD_FLUID_COW_CHILD",
        |game| {
            let oil = game.pack.assets.registry.default_state("oily:oil").unwrap();
            pool(game, oil, 12, 4);
            let cow = game.res.mob_types().get("minecraft:cow").unwrap().clone();
            let pig = game.res.mob_types().get("minecraft:pig").unwrap().clone();
            game.mobs
                .push(Mob::new(400, cow, Vec3::new(13.5, 64.0, 5.5), 0.0));
            game.mobs
                .push(Mob::new(401, pig, Vec3::new(13.5, 64.0, 6.5), 0.0));
            game.tick_creature_entities().unwrap();
            let swims = |id| {
                let m = game.mobs.iter().find(|m| m.id == id).unwrap();
                (m.is_in_liquid(), m.floats())
            };
            assert_eq!(swims(400), (true, true), "the cow's part lets it swim in oil");
            assert_eq!(swims(401), (false, false), "the pig has no part");
        },
    );
}
