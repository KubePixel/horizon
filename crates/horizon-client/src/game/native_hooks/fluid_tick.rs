use super::*;

impl GameLevel<'_> {
    /// The fluid at `pos` is about to run its scheduled tick (`FlowingFluid.tick`). `fluid` is
    /// `water`, `lava` or a mod fluid's id. Set `cancel` and the tick does nothing at all: no
    /// level change, no spreading and no new tick. The host is the level with its ticks, so a
    /// listener may schedule block and fluid ticks. Server-side.
    #[inline(always)]
    pub(in crate::game) fn native_fluid_tick(
        &self,
        ticks: &mut Ticks,
        dimension: LevelDimension,
        pos: BlockPos,
        fluid: &str,
        cancel: &mut bool,
    ) {
        self.fire_fluid_tick(ticks, dimension, pos, fluid, cancel);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{FluidTickEvent, Hooks, LevelTicksHost, Registrar};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    struct CancelWater(Arc<AtomicUsize>);
    #[mod_api::__subscriptions]
    impl Hooks for CancelWater {
        fn register(&self, _: &mut dyn Registrar, _: &mod_api::RegistrationContext) {}
        fn fluid_tick(
            &self,
            _: &mut dyn LevelTicksHost,
            event: &mut FluidTickEvent<'_>,
        ) -> mod_api::Flow {
            assert_eq!(event.dimension, LevelDimension::Overworld);
            assert_eq!(event.pos, BlockPos::new(5, 64, 7));
            assert_eq!(event.fluid, "water");
            self.0.fetch_add(1, Ordering::SeqCst);
            mod_api::Flow::Cancel
        }
    }

    #[test]
    #[ignore = "daily"]
    fn fluid_tick_dispatch_keeps_arguments_cancel_and_authority() {
        let heard = Arc::new(AtomicUsize::new(0));
        let mods: mod_api::Mods = vec![mod_api::ModEntry::new(
            "cancel-water",
            Box::new(CancelWater(heard.clone())),
        )]
        .into();
        mod_platform::testing::with_mods(mods, || {
            crate::game::native_guest_turn_tests::with_guests(|game| {
                game.options.dedicated = Some(Vec::new());
                game.world
                    .chunks
                    .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
                let pos = BlockPos::new(5, 64, 7);
                let flowing = game
                    .pack
                    .assets
                    .registry
                    .resolve(&horizon_world::chunk::BlockState {
                        name: "minecraft:water".into(),
                        properties: [("level".into(), "3".into())].into(),
                    })
                    .unwrap();
                game.world.set(pos.x, pos.y, pos.z, flowing).unwrap();
                game.with_level(|behaviours, level, ticks| {
                    level.native_authoritative = true;
                    assert!(!horizon_world::level::LevelAccess::allow_fluid_tick(
                        level, ticks, pos, "water"
                    ));
                    let before = ticks.fluids.count();
                    behaviours.scheduled_fluid_tick(level, ticks, pos);
                    assert_eq!(
                        ticks.fluids.count(),
                        before,
                        "cancel adds no scheduled tick"
                    );
                    level.native_authoritative = false;
                    assert!(horizon_world::level::LevelAccess::allow_fluid_tick(
                        level, ticks, pos, "water"
                    ));
                });
                assert_eq!(game.world.block(pos.x, pos.y, pos.z), flowing);
                assert_eq!(
                    heard.load(Ordering::SeqCst),
                    2,
                    "non-authoritative call never fires"
                );
            });
        });
    }

    /// Schedules, with no delay, a tick of the stone under each fluid that ticks.
    struct TickBelow(std::sync::OnceLock<mod_api::BlockKey>);
    #[mod_api::__subscriptions]
    impl Hooks for TickBelow {
        fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
            let _ = self.0.set(r.block_key("minecraft:stone"));
        }
        fn fluid_tick(
            &self,
            level: &mut dyn LevelTicksHost,
            event: &mut FluidTickEvent<'_>,
        ) -> mod_api::Flow {
            let below = [event.pos.x, event.pos.y - 1, event.pos.z];
            assert!(level.schedule_block_tick(below, *self.0.get().unwrap(), 0));
            mod_api::Flow::Continue
        }
    }

    /// A `fluid_tick` listener schedules a block tick through its host: water's
    /// scheduled tick leaves the stone under it with a tick queued.
    #[test]
    #[ignore = "daily"]
    fn a_fluid_tick_listener_schedules_a_block_tick() {
        let mods: mod_api::Mods = vec![mod_api::ModEntry::new(
            "tick-below",
            Box::new(TickBelow(Default::default())),
        )]
        .into();
        crate::game::api_values::install_parts(&mods).unwrap();
        mod_platform::testing::with_mods(mods, || {
            crate::game::native_guest_turn_tests::with_guests(|game| {
                game.options.dedicated = Some(Vec::new());
                game.world
                    .chunks
                    .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
                let registry = game.pack.assets.registry;
                let (pos, below) = (BlockPos::new(5, 64, 7), BlockPos::new(5, 63, 7));
                let stone = registry.default_state("minecraft:stone").unwrap();
                let water = registry.default_state("minecraft:water").unwrap();
                game.world.set(below.x, below.y, below.z, stone).unwrap();
                game.world.set(pos.x, pos.y, pos.z, water).unwrap();
                game.with_level(|behaviours, level, ticks| {
                    level.native_authoritative = true;
                    // The chunk joins the tick schedulers, as a loaded chunk does.
                    let empty = || horizon_core::ticks::ChunkTicks::from_saved(Vec::new());
                    let chunk = horizon_core::position::ChunkPos::new(0, 0);
                    ticks.add_chunk(chunk, empty(), empty()).unwrap();
                    let block = behaviours.block(stone);
                    assert!(!ticks.has_block_tick(below, block));
                    behaviours.scheduled_fluid_tick(level, ticks, pos);
                    assert!(ticks.has_block_tick(below, block));
                });
            });
        });
    }
}
