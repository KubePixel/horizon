// game-module-visibility: pub(crate)
//! The engine side of the feature types a mod registers (`Registrar::register_feature`) and of
//! the `feature_placing` hook: a mod's feature as the feature graph runs it on the worldgen
//! workers. `mod_api` keeps only the API's traits.
use super::native_worldgen::WorkerResources;
use horizon_core::nbt::Tag;
use horizon_world::native_worldgen_hooks::FeaturePlacing;
use horizon_world::registry::BlockRegistry;
use horizon_world::worldgen::{
    mod_features::{ModFeatureType, ModFeatureTypes, ModFeatureWorld},
    placement::PlacementQueryError,
    structure::processor::ProcessorRandom,
};
use mod_api::{
    BlockKey, BlockMetadata, BlockState, Feature, FeaturePlaceContext, HeightmapType, HookId,
    StructureRandom,
};
use std::sync::Arc;

/// A mod's feature, as the feature graph places it.
struct FeatureAdapter {
    id: String,
    inner: Arc<dyn Feature>,
}

/// The placement, as a [`FeaturePlaceContext`].
struct Placement<'a> {
    world: &'a mut dyn ModFeatureWorld,
    worker: &'a WorkerResources,
    registry: &'a BlockRegistry,
    random: &'a mut dyn ProcessorRandom,
    config: &'a Arc<Tag>,
    origin: [i32; 3],
}

impl FeaturePlaceContext for Placement<'_> {
    fn origin(&self) -> [i32; 3] {
        self.origin
    }
    fn config(&self) -> Arc<Tag> {
        self.config.clone()
    }
    fn random(&mut self) -> &mut dyn StructureRandom {
        self
    }
    fn metadata(&self) -> &dyn BlockMetadata {
        self.worker.metadata
    }
    fn state(&self, block: BlockKey) -> BlockState {
        self.worker.state(block)
    }
    fn state_with(&self, block: BlockKey, properties: &[(&str, &str)]) -> BlockState {
        self.worker.state_with(self.registry, block, properties)
    }
    fn is_air(&self, state: BlockState) -> bool {
        self.worker.is_air(state)
    }
    fn block(&mut self, pos: [i32; 3]) -> Option<BlockState> {
        let state = self.world.block_state(pos).ok()?;
        self.worker.index.to_api(state).ok()
    }
    fn set_block(&mut self, pos: [i32; 3], state: BlockState) -> bool {
        let Ok(state) = self.worker.index.to_engine(state) else {
            return false;
        };
        self.world.set_block(pos, state).unwrap_or(false)
    }
    fn fluid_is_empty(&mut self, pos: [i32; 3]) -> bool {
        self.world.fluid_is_empty(pos).unwrap_or(false)
    }
    fn height(&mut self, kind: HeightmapType, x: i32, z: i32) -> Option<i32> {
        self.world
            .height(super::native_structure_rules::engine_heightmap(kind), x, z)
            .ok()
    }
    fn build_height(&mut self) -> Option<[i32; 2]> {
        self.world.build_height().ok()
    }
    fn seed(&mut self) -> Option<i64> {
        self.world.seed().ok()
    }
}
impl StructureRandom for Placement<'_> {
    fn next_int_bound(&mut self, bound: i32) -> i32 {
        self.random.int(bound)
    }
    fn next_long(&mut self) -> i64 {
        self.random.long()
    }
    fn next_float(&mut self) -> f32 {
        self.random.float()
    }
    fn next_double(&mut self) -> f64 {
        self.random.double()
    }
    fn next_boolean(&mut self) -> bool {
        self.random.boolean()
    }
}

impl ModFeatureType for FeatureAdapter {
    fn prepare_config(&self, config: &serde_json::Value) -> Result<Arc<Tag>, String> {
        super::native_structure_rules::convert_config(&self.id, config)
    }
    fn place(
        &self,
        world: &mut dyn ModFeatureWorld,
        registry: &BlockRegistry,
        config: &Arc<Tag>,
        random: &mut dyn ProcessorRandom,
        origin: [i32; 3],
    ) -> Result<bool, PlacementQueryError> {
        let worker = WorkerResources::get(registry)?;
        let mut placement = Placement {
            world,
            worker,
            registry,
            random,
            config,
            origin,
        };
        Ok(self.inner.place(&mut placement))
    }
}

/// The feature types the mods registered, for the engine's feature decoder.
pub(in crate::game) fn installed_feature_types() -> ModFeatureTypes {
    mod_api::__private::feature_type_declarations()
        .into_iter()
        .map(|(id, inner)| {
            let adapter: Arc<dyn ModFeatureType> = Arc::new(FeatureAdapter {
                id: id.clone(),
                inner,
            });
            (id, adapter)
        })
        .collect()
}

/// `feature_placing`: false when a mod vetoed the feature. The structures are read, and
/// nothing built, only while a mod listens.
pub(crate) fn feature_may_place(placing: &mut FeaturePlacing<'_>) -> bool {
    if !mod_api::__private::listened(HookId::FeaturePlacing) {
        return true;
    }
    let structures: Vec<mod_api::StructureAt> = (placing.structures)()
        .into_iter()
        .map(|reach| mod_api::StructureAt::new(reach.structure, reach.in_box, reach.in_piece))
        .collect();
    let mut cancel = false;
    super::native_worldgen_parts::with_host(|host| {
        mod_api::world::feature_rules::native_feature_placing(
            host,
            placing.feature,
            placing.origin,
            &structures,
            &mut cancel,
        );
    });
    !cancel
}

/// `end_spikes`: `spikes` as the mods leave them. Nothing is converted while no mod listens.
pub(crate) fn end_spikes(seed: i64, spikes: &mut Vec<horizon_world::worldgen::end_spike::EndSpike>) {
    use horizon_world::worldgen::end_spike::EndSpike as Engine;
    if !mod_api::__private::listened(HookId::EndSpikes) {
        return;
    }
    let mut api: Vec<mod_api::EndSpike> = spikes
        .iter()
        .map(|s| mod_api::EndSpike {
            center_x: s.center_x,
            center_z: s.center_z,
            radius: s.radius,
            height: s.height,
            guarded: s.guarded,
        })
        .collect();
    super::native_worldgen_parts::with_host(|host| {
        mod_api::world::feature_rules::native_end_spikes(host, seed, &mut api);
    });
    *spikes = api
        .into_iter()
        .map(|s| Engine {
            center_x: s.center_x,
            center_z: s.center_z,
            radius: s.radius,
            height: s.height,
            guarded: s.guarded,
        })
        .collect();
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon_world::native_load_context::{DataLoadOrigin, LoadContext, LoadInputs};
    use horizon_world::native_worldgen_hooks::StructureReach;
    use mod_api::{FeaturePlacingEvent, Flow, Hooks, ModEntry, StructureAt, WorldgenHost};
    use mod_platform::testing;
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    /// The server's context, published as a server's resource load does.
    fn publish() {
        let registries = BTreeMap::from([("block".to_owned(), vec!["minecraft:stone".to_owned()])]);
        let root = std::env::temp_dir().join("horizon-feature-rules-no-settings");
        let load = LoadContext::new(
            DataLoadOrigin::ServerDataLoad,
            Arc::new(LoadInputs::new(registries, root)),
            [],
        );
        horizon_world::native_worldgen_hooks::publish_context(Arc::new(load.worldgen_context([])));
    }

    /// Asks the hook for `feature` at `origin`, with `reach` standing in for the region's starts;
    /// returns whether it may place and how often the starts were read.
    fn ask(feature: &str, origin: [i32; 3], reach: &[StructureReach]) -> (bool, usize) {
        publish();
        let mut reads = 0;
        let mut structures = || {
            reads += 1;
            reach.to_vec()
        };
        let allowed = feature_may_place(&mut FeaturePlacing {
            feature,
            origin,
            structures: &mut structures,
        });
        (allowed, reads)
    }

    /// Refuses a lake inside a structure, and records what it was asked.
    struct NoLakesInStructures(Arc<Mutex<Vec<String>>>);
    #[mod_api::__subscriptions]
    impl Hooks for NoLakesInStructures {
        fn feature_placing(
            &self,
            _: &dyn WorldgenHost,
            event: &mut FeaturePlacingEvent<'_>,
        ) -> Flow {
            self.0.lock().unwrap().push(format!(
                "{} {:?} {:?}",
                event.feature, event.origin, event.structures
            ));
            if event.feature == "minecraft:lake" && !event.structures.is_empty() {
                return Flow::Cancel;
            }
            Flow::Continue
        }
    }

    /// Gives the island one pillar of its own and drops the last of vanilla's.
    struct OwnIsland;
    #[mod_api::__subscriptions]
    impl Hooks for OwnIsland {
        fn end_spikes(&self, _: &dyn WorldgenHost, event: &mut mod_api::EndSpikesEvent<'_>) {
            assert_eq!(event.seed, 77, "the level's seed");
            assert_eq!(event.spikes.len(), 10, "vanilla's ten arrive");
            event.spikes.pop();
            event.spikes.push(mod_api::EndSpike {
                center_x: 0,
                center_z: 0,
                radius: 4,
                height: 100,
                guarded: true,
            });
        }
    }

    #[test]
    fn a_mod_replaces_the_pillars_of_the_main_island() {
        use horizon_world::worldgen::end_spike::{spikes_for_seed, EndSpike};
        let vanilla = spikes_for_seed(77);
        assert_eq!(vanilla.len(), 10);
        testing::with_mods(Vec::<ModEntry>::new().into(), || {
            publish();
            let mut spikes = vanilla.clone();
            end_spikes(77, &mut spikes);
            assert_eq!(spikes, vanilla, "no listener: vanilla's");
        });
        let mods = vec![ModEntry::new("island", Box::new(OwnIsland))];
        testing::with_mods(mods.into(), || {
            publish();
            let mut spikes = vanilla.clone();
            end_spikes(77, &mut spikes);
            assert_eq!(spikes.len(), 10);
            assert_eq!(spikes[..9], vanilla[..9]);
            assert_eq!(
                spikes[9],
                EndSpike {
                    center_x: 0,
                    center_z: 0,
                    radius: 4,
                    height: 100,
                    guarded: true
                }
            );
        });
    }

    #[test]
    fn a_mod_vetoes_a_feature_inside_a_structure_and_sees_which() {
        let village = [StructureReach {
            structure: "minecraft:village_plains".into(),
            in_box: true,
            in_piece: false,
        }];
        testing::with_mods(Vec::<ModEntry>::new().into(), || {
            // No listener: allowed, and the region's starts are never read.
            assert_eq!(ask("minecraft:lake", [1, 64, 2], &village), (true, 0));
        });
        let asked = Arc::new(Mutex::new(Vec::new()));
        let mods = vec![ModEntry::new(
            "veto",
            Box::new(NoLakesInStructures(asked.clone())),
        )];
        testing::with_mods(mods.into(), || {
            assert_eq!(ask("minecraft:lake", [1, 64, 2], &village), (false, 1));
            assert_eq!(ask("minecraft:lake", [1, 64, 2], &[]), (true, 1));
            assert_eq!(ask("minecraft:geode", [1, 64, 2], &village), (true, 1));
        });
        assert_eq!(
            asked.lock().unwrap()[0],
            format!(
                "minecraft:lake [1, 64, 2] {:?}",
                [StructureAt::new(
                    "minecraft:village_plains".into(),
                    true,
                    false
                )]
            )
        );
    }
}
