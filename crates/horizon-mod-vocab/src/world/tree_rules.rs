//! Tree parts a mod registers in code: the trunk placer, foliage placer and block state
//! provider types a configured `minecraft:tree` names. Handed over once at startup by
//! [`Registrar::register_trunk_placer_type`](crate::Registrar::register_trunk_placer_type),
//! [`Registrar::register_foliage_placer_type`](crate::Registrar::register_foliage_placer_type)
//! and
//! [`Registrar::register_state_provider_type`](crate::Registrar::register_state_provider_type).
//!
//! As for [`Feature`](crate::Feature), there is no `Host`: a tree grows on the worldgen worker
//! threads (and the server thread for a sapling), so a type is `Send + Sync`, keeps no mutable
//! state and draws only from the context's random.
use crate::{BlockKey, BlockMetadata, BlockState, StructureRandom};
use horizon_core::nbt::Tag;
use std::sync::Arc;

/// Where a foliage placer is asked to grow leaves: vanilla's
/// `FoliagePlacer.FoliageAttachment`, which a trunk placer returns for each crown.
// exhaustive: mods build it as place_trunk's answer
#[derive(Clone, Copy, Debug, PartialEq, Eq, horizon_mod_api_macros::Wire)]
pub struct FoliageAttachment {
    /// `FoliageAttachment.pos`: the crown's centre.
    pub pos: [i32; 3],
    /// `FoliageAttachment.radiusOffset`.
    pub radius_offset: i32,
    /// `FoliageAttachment.doubleTrunk`: a two-by-two trunk's crown.
    pub double_trunk: bool,
}

/// What a trunk or foliage placer reads and writes while a tree grows: vanilla's
/// `TreeFeature` placement context (`LevelSimulatedReader`, `BiConsumer<BlockPos, BlockState>`
/// and the tree's `TreeConfiguration`), as far as placers use them.
pub trait TreeContext {
    /// The placer's own JSON object (`type` and its fields) as NBT, converted once at load.
    fn config(&self) -> Arc<Tag>;
    /// The tree's random, which draws in call order.
    fn random(&mut self) -> &mut dyn StructureRandom;
    /// Immutable block metadata for this worker's resource snapshot.
    fn metadata(&self) -> &dyn BlockMetadata;
    /// The block's default state.
    fn state(&self, block: BlockKey) -> BlockState;
    /// A block state with partial properties; missing properties keep defaults.
    fn state_with(&self, block: BlockKey, properties: &[(&str, &str)]) -> BlockState;
    /// `BlockState.isAir`.
    fn is_air(&self, state: BlockState) -> bool;
    /// `LevelSimulatedReader.getBlockState`, or `None` outside the region.
    fn block(&mut self, pos: [i32; 3]) -> Option<BlockState>;
    /// `TreeFeature.validTreePos`: air, leaves, replaceable plants and the other blocks a tree
    /// may grow through at `pos`.
    fn valid_tree_pos(&mut self, pos: [i32; 3]) -> bool;
    /// `TrunkPlacer.placeLog`: place the tree's `trunk_provider` state at `pos` when
    /// `valid_tree_pos` allows it; whether it did.
    fn place_log(&mut self, pos: [i32; 3]) -> bool;
    /// `TrunkPlacer.placeLogIfFree`: `place_log` when the block at `pos` is free for a tree.
    fn place_log_if_free(&mut self, pos: [i32; 3]);
    /// `TrunkPlacer.placeBelowTrunkBlock`: the tree's `below_trunk_provider` state (or what the
    /// `on_tree_grow` parts of the block there place) at `pos`.
    fn place_below_trunk(&mut self, pos: [i32; 3]);
    /// `FoliagePlacer.tryPlaceLeaf`: place the tree's `foliage_provider` state at `pos`, where a
    /// leaf may go; whether it did.
    fn place_leaf(&mut self, pos: [i32; 3]) -> bool;
    /// The foliage placer's `offset` provider, sampled (`FoliagePlacer.offset.sample`).
    /// 0 outside a foliage placer.
    fn sample_foliage_offset(&mut self) -> i32;
}

/// A mod's trunk placer: vanilla's `TrunkPlacer` subclass, whose type a tree's `trunk_placer`
/// names as `"type": "modid:thing"` beside the `base_height`, `height_rand_a` and
/// `height_rand_b` every trunk placer has. Implemented once, kept by the game; deterministic
/// and stateless.
pub trait TrunkPlacerType: Send + Sync + 'static {
    /// `TrunkPlacer.placeTrunk`: place the trunk of a tree `tree_height` tall rooted at
    /// `origin` and answer where its foliage attaches.
    fn place_trunk(
        &self,
        context: &mut dyn TreeContext,
        tree_height: i32,
        origin: [i32; 3],
    ) -> Vec<FoliageAttachment>;
}

/// A mod's foliage placer: vanilla's `FoliagePlacer` subclass, whose type a tree's
/// `foliage_placer` names as `"type": "modid:thing"` beside the `radius` and `offset` every
/// foliage placer has. Implemented once, kept by the game; deterministic and stateless.
pub trait FoliagePlacerType: Send + Sync + 'static {
    /// `FoliagePlacer.foliageHeight`: how tall the crown is, for a tree `tree_height` tall.
    /// The engine draws it before the trunk, as vanilla does.
    fn foliage_height(&self, context: &mut dyn TreeContext, tree_height: i32) -> i32;
    /// `FoliagePlacer.createFoliage`: place the crown at `attachment`, `foliage_height` tall
    /// with `leaf_radius` as the placer's `radius` sampled.
    fn create_foliage(
        &self,
        context: &mut dyn TreeContext,
        tree_height: i32,
        attachment: FoliageAttachment,
        foliage_height: i32,
        leaf_radius: i32,
    );
}

/// What a mod's block state provider reads: vanilla's `RandomSource` and `BlockPos` arguments
/// of `BlockStateProvider.getState`, and the level a provider may read.
pub trait StateProviderContext {
    /// The provider's own JSON object (`type` and its fields) as NBT, converted once at load.
    fn config(&self) -> Arc<Tag>;
    /// The random of the feature that asks the provider, which draws in call order.
    fn random(&mut self) -> &mut dyn StructureRandom;
    /// Immutable block metadata for this worker's resource snapshot.
    fn metadata(&self) -> &dyn BlockMetadata;
    /// The block's default state.
    fn state(&self, block: BlockKey) -> BlockState;
    /// A block state with partial properties; missing properties keep defaults.
    fn state_with(&self, block: BlockKey, properties: &[(&str, &str)]) -> BlockState;
    /// The block at `pos` in the region being generated, or `None` outside it.
    fn block(&mut self, pos: [i32; 3]) -> Option<BlockState>;
}

/// A mod's block state provider: a `BlockStateProvider` subclass, whose type a feature names
/// as `{"type": "modid:thing"}` wherever it takes a provider. Implemented once, kept by the
/// game; deterministic and stateless.
pub trait BlockStateProviderType: Send + Sync + 'static {
    /// `BlockStateProvider.getOptionalState`: the state to place at `pos`, or `None` to place
    /// nothing there (`getState` then answers the block already there).
    fn state(&self, context: &mut dyn StateProviderContext, pos: [i32; 3]) -> Option<BlockState>;
}

/// A registered trunk placer type, for the game's startup adapter.
pub(crate) struct TrunkPlacerTypeInfo {
    pub(crate) id: Box<str>,
    pub(crate) ty: Arc<dyn TrunkPlacerType>,
}
/// A registered foliage placer type, for the game's startup adapter.
pub(crate) struct FoliagePlacerTypeInfo {
    pub(crate) id: Box<str>,
    pub(crate) ty: Arc<dyn FoliagePlacerType>,
}
/// A registered state provider type, for the game's startup adapter.
pub(crate) struct StateProviderTypeInfo {
    pub(crate) id: Box<str>,
    pub(crate) ty: Arc<dyn BlockStateProviderType>,
}

/// Registered trunk placer types, for the hidden game integration boundary.
// hidden: the game's startup adapter reads the registered types; mods declare them through the registrar.
#[doc(hidden)]
pub fn trunk_placer_type_declarations() -> Vec<(String, Arc<dyn TrunkPlacerType>)> {
    crate::parts::installed_trunk_placer_type_list()
        .iter()
        .map(|info| (info.id.to_string(), info.ty.clone()))
        .collect()
}
/// Registered foliage placer types, for the hidden game integration boundary.
// hidden: the game's startup adapter reads the registered types; mods declare them through the registrar.
#[doc(hidden)]
pub fn foliage_placer_type_declarations() -> Vec<(String, Arc<dyn FoliagePlacerType>)> {
    crate::parts::installed_foliage_placer_type_list()
        .iter()
        .map(|info| (info.id.to_string(), info.ty.clone()))
        .collect()
}
/// Registered state provider types, for the hidden game integration boundary.
// hidden: the game's startup adapter reads the registered types; mods declare them through the registrar.
#[doc(hidden)]
pub fn state_provider_type_declarations() -> Vec<(String, Arc<dyn BlockStateProviderType>)> {
    crate::parts::installed_state_provider_type_list()
        .iter()
        .map(|info| (info.id.to_string(), info.ty.clone()))
        .collect()
}
