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

/// Loses twice as much in one row of the world, whatever the fluid declares.
struct Thick;
#[mod_api::horizon_part]
impl FluidPart for Thick {
    fn fluid_rules(&self, _: &dyn LevelHost, event: &mut FluidRulesEvent<'_>) {
        assert_eq!(event.fluid, "oily:oil");
        if event.pos.z == THICK_ROW {
            event.drop_off *= 2;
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
        r.declare_world_fluid("brine", brine);
        r.fluid_part("oily:oil", Thick);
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
            game.play_bucket_fill_sound(filled.unwrap(), [4.5, 64.5, 4.5]);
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
