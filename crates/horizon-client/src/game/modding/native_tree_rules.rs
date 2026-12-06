//! The engine side of the tree parts a mod registers (`register_trunk_placer_type`,
//! `register_foliage_placer_type`, `register_state_provider_type`): a mod's placers and
//! providers as the tree feature and the state provider decoder run them on the worldgen
//! workers. `mod_api` keeps only the API's traits.
use super::native_worldgen::WorkerResources;
use horizon_core::nbt::Tag;
use horizon_world::registry::{BlockRegistry, BlockStateId};
use horizon_world::worldgen::{
    mod_features::ModFeatureWorld,
    mod_tree_parts::{
        ModAttachment, ModFoliageType, ModStateProviderType, ModTreeParts, ModTreeWorld,
        ModTrunkType,
    },
    placement::PlacementQueryError,
    structure::processor::ProcessorRandom,
};
use mod_api::{
    BlockKey, BlockMetadata, BlockState, BlockStateProviderType, FoliageAttachment,
    FoliagePlacerType, StateProviderContext, StructureRandom, TreeContext, TrunkPlacerType,
};
use std::sync::Arc;

/// The tree, as a [`TreeContext`].
struct Tree<'a> {
    world: &'a mut dyn ModTreeWorld,
    worker: &'a WorkerResources,
    registry: &'a BlockRegistry,
    config: &'a Arc<Tag>,
}

impl TreeContext for Tree<'_> {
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
    fn valid_tree_pos(&mut self, pos: [i32; 3]) -> bool {
        self.world.valid_tree_pos(pos).unwrap_or(false)
    }
    fn place_log(&mut self, pos: [i32; 3]) -> bool {
        self.world.place_log(pos).unwrap_or(false)
    }
    fn place_log_if_free(&mut self, pos: [i32; 3]) {
        let _ = self.world.place_log_if_free(pos);
    }
    fn place_below_trunk(&mut self, pos: [i32; 3]) {
        let _ = self.world.place_below_trunk(pos);
    }
    fn place_leaf(&mut self, pos: [i32; 3]) -> bool {
        self.world.place_leaf(pos).unwrap_or(false)
    }
    fn sample_foliage_offset(&mut self) -> i32 {
        self.world.sample_foliage_offset().unwrap_or(0)
    }
}
impl StructureRandom for Tree<'_> {
    fn next_int_bound(&mut self, bound: i32) -> i32 {
        self.world.random().int(bound)
    }
    fn next_long(&mut self) -> i64 {
        self.world.random().long()
    }
    fn next_float(&mut self) -> f32 {
        self.world.random().float()
    }
    fn next_double(&mut self) -> f64 {
        self.world.random().double()
    }
    fn next_boolean(&mut self) -> bool {
        self.world.random().boolean()
    }
}

/// Run `with` over the tree as a mod sees it.
fn with_tree<T>(
    world: &mut dyn ModTreeWorld,
    registry: &BlockRegistry,
    config: &Arc<Tag>,
    with: impl FnOnce(&mut Tree<'_>) -> T,
) -> Result<T, PlacementQueryError> {
    let worker = WorkerResources::get(registry)?;
    Ok(with(&mut Tree {
        world,
        worker,
        registry,
        config,
    }))
}

struct TrunkAdapter {
    id: String,
    inner: Arc<dyn TrunkPlacerType>,
}
impl ModTrunkType for TrunkAdapter {
    fn prepare_config(&self, config: &serde_json::Value) -> Result<Arc<Tag>, String> {
        super::native_structure_rules::convert_config(&self.id, config)
    }
    fn place_trunk(
        &self,
        world: &mut dyn ModTreeWorld,
        registry: &BlockRegistry,
        config: &Arc<Tag>,
        tree_height: i32,
        origin: [i32; 3],
    ) -> Result<Vec<ModAttachment>, PlacementQueryError> {
        with_tree(world, registry, config, |tree| {
            self.inner
                .place_trunk(tree, tree_height, origin)
                .into_iter()
                .map(|a| ModAttachment {
                    pos: a.pos,
                    radius_offset: a.radius_offset,
                    double_trunk: a.double_trunk,
                })
                .collect()
        })
    }
}

struct FoliageAdapter {
    id: String,
    inner: Arc<dyn FoliagePlacerType>,
}
impl ModFoliageType for FoliageAdapter {
    fn prepare_config(&self, config: &serde_json::Value) -> Result<Arc<Tag>, String> {
        super::native_structure_rules::convert_config(&self.id, config)
    }
    fn foliage_height(
        &self,
        world: &mut dyn ModTreeWorld,
        registry: &BlockRegistry,
        config: &Arc<Tag>,
        tree_height: i32,
    ) -> Result<i32, PlacementQueryError> {
        with_tree(world, registry, config, |tree| {
            self.inner.foliage_height(tree, tree_height)
        })
    }
    fn create_foliage(
        &self,
        world: &mut dyn ModTreeWorld,
        registry: &BlockRegistry,
        config: &Arc<Tag>,
        tree_height: i32,
        attachment: ModAttachment,
        foliage_height: i32,
        leaf_radius: i32,
    ) -> Result<(), PlacementQueryError> {
        let attachment = FoliageAttachment {
            pos: attachment.pos,
            radius_offset: attachment.radius_offset,
            double_trunk: attachment.double_trunk,
        };
        with_tree(world, registry, config, |tree| {
            self.inner
                .create_foliage(tree, tree_height, attachment, foliage_height, leaf_radius);
        })
    }
}

/// The feature asking a mod's provider, as a [`StateProviderContext`].
struct Provider<'a> {
    world: &'a mut dyn ModFeatureWorld,
    random: &'a mut dyn ProcessorRandom,
    worker: &'a WorkerResources,
    registry: &'a BlockRegistry,
    config: &'a Arc<Tag>,
}
impl StateProviderContext for Provider<'_> {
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
    fn block(&mut self, pos: [i32; 3]) -> Option<BlockState> {
        let state = self.world.block_state(pos).ok()?;
        self.worker.index.to_api(state).ok()
    }
}
impl StructureRandom for Provider<'_> {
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

struct ProviderAdapter {
    id: String,
    inner: Arc<dyn BlockStateProviderType>,
}
impl ModStateProviderType for ProviderAdapter {
    fn prepare_config(&self, config: &serde_json::Value) -> Result<Arc<Tag>, String> {
        super::native_structure_rules::convert_config(&self.id, config)
    }
    fn state(
        &self,
        world: &mut dyn ModFeatureWorld,
        registry: &BlockRegistry,
        config: &Arc<Tag>,
        random: &mut dyn ProcessorRandom,
        pos: [i32; 3],
    ) -> Result<Option<BlockStateId>, PlacementQueryError> {
        let worker = WorkerResources::get(registry)?;
        let mut provider = Provider {
            world,
            random,
            worker,
            registry,
            config,
        };
        let Some(state) = self.inner.state(&mut provider, pos) else {
            return Ok(None);
        };
        worker.index.to_engine(state).map(Some).map_err(|_| {
            PlacementQueryError::Failed(format!("{}: a state the game lacks", self.id))
        })
    }
}

/// The tree parts the mods registered, for the engine's tree and provider decoders.
pub(in crate::game) fn installed_tree_parts() -> ModTreeParts {
    ModTreeParts {
        trunks: mod_api::__private::trunk_placer_type_declarations()
            .into_iter()
            .map(|(id, inner)| {
                let adapter: Arc<dyn ModTrunkType> = Arc::new(TrunkAdapter {
                    id: id.clone(),
                    inner,
                });
                (id, adapter)
            })
            .collect(),
        foliage: mod_api::__private::foliage_placer_type_declarations()
            .into_iter()
            .map(|(id, inner)| {
                let adapter: Arc<dyn ModFoliageType> = Arc::new(FoliageAdapter {
                    id: id.clone(),
                    inner,
                });
                (id, adapter)
            })
            .collect(),
        providers: mod_api::__private::state_provider_type_declarations()
            .into_iter()
            .map(|(id, inner)| {
                let adapter: Arc<dyn ModStateProviderType> = Arc::new(ProviderAdapter {
                    id: id.clone(),
                    inner,
                });
                (id, adapter)
            })
            .collect(),
    }
}
