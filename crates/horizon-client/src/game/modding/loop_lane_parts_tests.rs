//! Entity part methods the movement loop asks of an entity type: `entity_fluid_vertical`
//! (`jumpInFluid`, `sinkInFluid`), `entity_can_swim_in_fluid` (`canSwimInFluidType`),
//! `entity_can_drown_in_fluid` (`canDrownInFluidType`) and `entity_can_trample` (`canTrample`).
//! A pig and the player have parts; a cow has none and keeps vanilla's answer.
use super::native_entity_refs::tests::{run_fresh_cases, with_game};
use horizon_client::{
    chunk::Chunk,
    motion::{MotionWorld, PlayerMotion},
    sprint::Keys,
};
use horizon_core::geometry::Vec3;
use mod_api::LoopContext;
use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};

static JUMPS_SEEN: AtomicU32 = AtomicU32::new(0);

struct Extended;
#[mod_api::horizon_part]
impl mod_api::EntityPart for Extended {
    fn entity_fluid_vertical(
        &self,
        _: &dyn LoopContext,
        event: &mut mod_api::EntityFluidVerticalEvent<'_>,
    ) {
        if event.kind == "minecraft:player" {
            assert_eq!((event.fluid, event.sinking), ("minecraft:water", false));
            JUMPS_SEEN.fetch_add(1, Ordering::Relaxed);
        }
        event.speed += if event.sinking { -1.0 } else { 1.0 };
    }
    fn entity_can_swim_in_fluid(
        &self,
        _: &dyn LoopContext,
        event: &mut mod_api::EntityCanSwimInFluidEvent<'_>,
    ) {
        event.can_swim = event.fluid == "minecraft:lava";
    }
    fn entity_can_drown_in_fluid(
        &self,
        _: &dyn LoopContext,
        event: &mut mod_api::EntityCanDrownInFluidEvent<'_>,
    ) {
        event.can_drown = !event.can_drown;
    }
    fn entity_can_trample(
        &self,
        _: &dyn LoopContext,
        event: &mut mod_api::EntityCanTrampleEvent<'_>,
    ) {
        event.can_trample = !event.can_trample;
    }
    fn entity_fluid_travel(
        &self,
        _: &dyn LoopContext,
        event: &mut mod_api::EntityFluidTravelEvent<'_>,
    ) {
        if event.kind == "minecraft:pig" || REPLACE_PLAYER.load(Ordering::Relaxed) {
            *event.velocity = [event.input[0], event.velocity[1] + 1.0, event.input[2]];
            *event.after_drag = Some([0.5, 1.0, 0.5]);
        }
    }
}
static REPLACE_PLAYER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
struct ExtendedMod;
#[mod_api::__subscriptions]
impl mod_api::Hooks for ExtendedMod {
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        r.entity_part("minecraft:pig", Extended);
        r.entity_part("minecraft:player", Extended);
    }
}

fn install() {
    let entries = || vec![mod_api::ModEntry::new("loop_lane", Box::new(ExtendedMod))];
    mod_platform::__private::install(entries().into());
    crate::game::api_values::install_parts(&entries()).unwrap();
}

/// Run `body` in a fresh process with the parts installed.
fn isolated(name: &str, body: impl FnOnce(&mut crate::game::Game<'_>)) {
    if run_fresh_cases(
        &format!("game::loop_lane_parts_tests::{name}"),
        "HORIZON_LOOP_LANE_PART_CHILD",
        &["valid"],
    ) {
        return;
    }
    crate::entry::install_client_hooks();
    install();
    with_game(|game| body(game));
}

/// A part answers for its type's jump and sink in a fluid; a type with no part is left alone.
#[test]
#[ignore = "daily"]
fn a_part_edits_its_types_rise_and_sink_in_a_fluid() {
    isolated(
        "a_part_edits_its_types_rise_and_sink_in_a_fluid",
        |game| {
            let ctx = &game.loop_context;
            let ask = |kind: &str, sinking: bool| {
                let mut speed = 0.04;
                horizon_client::motion::native_living_fluid_vertical(
                    ctx,
                    1,
                    kind,
                    "minecraft:water",
                    sinking,
                    &mut speed,
                );
                speed
            };
            assert_eq!(ask("minecraft:pig", false), 1.04);
            assert_eq!(ask("minecraft:pig", true), -0.96);
            assert_eq!(ask("minecraft:cow", false), 0.04);
            // The player's own jump in water reaches the player type's part.
            game.world
                .chunks
                .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
            let water = game
                .pack
                .assets
                .registry
                .default_state("minecraft:water")
                .unwrap();
            for y in 60..=70 {
                game.world.set(5, y, 5, water).unwrap();
            }
            let mut player = PlayerMotion::new(game.motion, Vec3::new(5.5, 64.0, 5.5)).unwrap();
            player.entity_id = 3;
            let mut world = MotionWorld {
                entities: &[],
                player: &mut player,
                scene: &mut game.world,
                assets: &game.pack.assets,
                collision_binding: game.collision,
                resources: game.motion,
                health: &game.health_resources,
                loop_context: &game.loop_context,
                damage_hooks: &game.damage_hooks,
                tag_items: Some(game.res.items()),
                block_registries: Some(&game.pack.block_registries),
            };
            let jump = Keys {
                jump: true,
                ..Keys::default()
            };
            for _ in 0..3 {
                world.controlled_simulation_tick(jump).unwrap();
            }
            assert!(JUMPS_SEEN.load(Ordering::Relaxed) >= 1);
        },
    );
}

/// A part answers whether its type swims in a fluid; the player type's part reaches the
/// movement loop's own test.
#[test]
#[ignore = "daily"]
fn a_part_answers_whether_its_type_swims_in_a_fluid() {
    isolated("a_part_answers_whether_its_type_swims_in_a_fluid", |game| {
        let ask = |kind: &str, fluid: &str| {
            let mut can = fluid == "minecraft:water";
            horizon_client::motion::native_can_swim_in_fluid(
                &game.loop_context,
                1,
                kind,
                fluid,
                false,
                &mut can,
            );
            can
        };
        assert!(!ask("minecraft:pig", "minecraft:water"));
        assert!(ask("minecraft:pig", "minecraft:lava"));
        assert!(ask("minecraft:cow", "minecraft:water"));
        assert!(!ask("minecraft:cow", "minecraft:lava"));
    });
}

/// A part flips whether its type drowns in a fluid; a type with no part keeps the fluid's answer.
#[test]
#[ignore = "daily"]
fn a_part_answers_whether_its_type_drowns_in_a_fluid() {
    isolated("a_part_answers_whether_its_type_drowns_in_a_fluid", |game| {
        let ask = |kind: &str| {
            let mut drowns = true;
            horizon_client::breathing::native_entity_can_drown_in_fluid(
                &game.loop_context,
                1,
                kind,
                "minecraft:water",
                &mut drowns,
            );
            drowns
        };
        assert!(!ask("minecraft:pig"));
        assert!(!ask("minecraft:player"));
        assert!(ask("minecraft:cow"));
    });
}

/// A part overrides vanilla's trample answer for its type, either way.
#[test]
#[ignore = "daily"]
fn a_part_answers_whether_its_type_tramples_farmland() {
    isolated("a_part_answers_whether_its_type_tramples_farmland", |game| {
        let ask = |kind: &str, vanilla: bool| {
            let mut can = vanilla;
            horizon_client::landing::native_entity_can_trample(
                &game.loop_context,
                1,
                kind,
                [0, 64, 0],
                0,
                3.0,
                &mut can,
            );
            can
        };
        assert!(!ask("minecraft:pig", true));
        assert!(ask("minecraft:pig", false));
        assert!(ask("minecraft:cow", true));
        assert!(!ask("minecraft:cow", false));
    });
}

/// A part replaces its type's in-fluid step: the velocity to move by and the factor after the
/// move come back; a type with no part, or one whose part declines, keeps vanilla's step.
#[test]
#[ignore = "daily"]
fn a_part_replaces_its_types_fluid_travel() {
    isolated("a_part_replaces_its_types_fluid_travel", |game| {
        let ask = |kind: &str| {
            horizon_client::motion::replaced_fluid_travel(
                &game.loop_context,
                1,
                kind,
                "minecraft:water",
                [0.25, 0.0, 0.5],
                [0.1, 0.2, 0.3],
            )
        };
        assert_eq!(
            ask("minecraft:pig"),
            Some(([0.25, 1.2, 0.5], [0.5, 1.0, 0.5]))
        );
        assert_eq!(ask("minecraft:cow"), None);
        // The player type's part reaches the player's own step in water.
        game.world
            .chunks
            .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
        let water = game
            .pack
            .assets
            .registry
            .default_state("minecraft:water")
            .unwrap();
        for y in 60..=70 {
            game.world.set(5, y, 5, water).unwrap();
        }
        let mut player = PlayerMotion::new(game.motion, Vec3::new(5.5, 64.0, 5.5)).unwrap();
        player.entity_id = 3;
        let mut world = MotionWorld {
            entities: &[],
            player: &mut player,
            scene: &mut game.world,
            assets: &game.pack.assets,
            collision_binding: game.collision,
            resources: game.motion,
            health: &game.health_resources,
            loop_context: &game.loop_context,
            damage_hooks: &game.damage_hooks,
            tag_items: Some(game.res.items()),
            block_registries: Some(&game.pack.block_registries),
        };
        REPLACE_PLAYER.store(true, Ordering::Relaxed);
        for _ in 0..2 {
            world.controlled_simulation_tick(Keys::default()).unwrap();
        }
        // Each replaced step adds 1.0 to the vertical velocity, kept whole by the part's
        // factor; vanilla's water drag would never get it this high.
        assert!(world.player.velocity.y > 1.0, "{:?}", world.player.velocity);
    });
}

/// A part's `entity_can_swim_in_fluid` answer overrides the fluid's in the engine, for the player
/// and for a mob: with the part, a sprinting player and a pig do not swim in water; a pig does in
/// lava; a cow, with no part, is left alone.
#[test]
#[ignore = "daily"]
fn a_part_overrides_whether_an_entity_swims_in_a_fluid_it_is_in() {
    isolated("a_part_overrides_whether_an_entity_swims_in_a_fluid_it_is_in", |game| {
        use horizon_client::mobs::Mob;
        game.resolve_parts().unwrap();
        game.world
            .chunks
            .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
        let registry = game.pack.assets.registry;
        let stone = registry.default_state("minecraft:stone").unwrap();
        let water = registry.default_state("minecraft:water").unwrap();
        let lava = registry.default_state("minecraft:lava").unwrap();
        for x in 0..16 {
            for z in 0..16 {
                game.world.set(x, 63, z, stone).unwrap();
            }
        }
        for (x0, block) in [(1, water), (6, lava)] {
            for dx in 0..3 {
                for dy in 0..3 {
                    for dz in 0..3 {
                        game.world.set(x0 + dx, 64 + dy, 1 + dz, block).unwrap();
                    }
                }
            }
        }
        // The player sprints in the pool; the part says water is not for swimming.
        let mut player = PlayerMotion::new(game.motion, Vec3::new(2.5, 64.0, 2.5)).unwrap();
        player.sprinting = true;
        {
            let mut world = MotionWorld {
                entities: &[],
                player: &mut player,
                scene: &mut game.world,
                assets: &game.pack.assets,
                collision_binding: game.collision,
                resources: game.motion,
                health: &game.health_resources,
                loop_context: &game.loop_context,
                damage_hooks: &game.damage_hooks,
                tag_items: Some(game.res.items()),
                block_registries: Some(&game.pack.block_registries),
            };
            for _ in 0..3 {
                world.fluid_base_tick().unwrap();
            }
        }
        assert!(!player.swimming, "the part says water is not for swimming");
        // Mobs: a pig in water, a pig in lava, a cow in water.
        game.next_entity = game.next_entity.max(10);
        let pig = game.res.mob_types().get("minecraft:pig").unwrap().clone();
        let cow = game.res.mob_types().get("minecraft:cow").unwrap().clone();
        for (id, kind, x, z) in [(1, &pig, 2.5, 2.5), (2, &pig, 7.5, 2.5), (3, &cow, 2.5, 3.5)] {
            game.mobs
                .push(Mob::new(id, kind.clone(), Vec3::new(x, 64.0, z), 0.0));
        }
        game.tick_creature_entities().unwrap();
        let ask = |game: &crate::game::Game<'_>, id| {
            game.mobs.iter().find(|m| m.id == id).unwrap().extra.swim_ask
        };
        assert_eq!(ask(game, 1), Some(false));
        assert_eq!(ask(game, 2), Some(true));
        assert_eq!(ask(game, 3), None);
    });
}
