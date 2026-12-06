//! Worldgen features a mod registers in code, and the hook that lets a mod veto the
//! features the game places. Handed over once at startup by
//! [`Registrar::register_feature`](crate::Registrar::register_feature).
//!
//! As for [`StructureProcessor`](crate::StructureProcessor), there is no `Host`: a
//! feature places on the worldgen worker threads, in the region being generated, so a
//! type is `Send + Sync`, keeps no mutable state and draws only from the context's
//! random, which makes it deterministic for the seed.
use crate::{BlockKey, BlockMetadata, BlockState, HeightmapType, StructureAt, StructureRandom};
use horizon_core::nbt::Tag;
use std::sync::Arc;

/// What a mod's feature reads and writes while it places: the region the chunk's
/// features generate in, vanilla's `FeaturePlaceContext` and the `WorldGenLevel` it
/// carries, as far as features use them.
pub trait FeaturePlaceContext {
    /// `FeaturePlaceContext.origin`: where the feature was asked to place.
    fn origin(&self) -> [i32; 3];
    /// `FeaturePlaceContext.config`: the configured feature's `config` object, as NBT,
    /// converted once at load.
    fn config(&self) -> Arc<Tag>;
    /// `FeaturePlaceContext.random`: the feature's random, which draws in call order.
    fn random(&mut self) -> &mut dyn StructureRandom;
    /// Immutable block metadata for this worker's resource snapshot.
    fn metadata(&self) -> &dyn BlockMetadata;
    /// The block's default state.
    fn state(&self, block: BlockKey) -> BlockState;
    /// A block state with partial properties; missing properties keep defaults.
    fn state_with(&self, block: BlockKey, properties: &[(&str, &str)]) -> BlockState;
    /// `BlockState.isAir`.
    fn is_air(&self, state: BlockState) -> bool;
    /// `WorldGenLevel.getBlockState`, or `None` outside the region.
    fn block(&mut self, pos: [i32; 3]) -> Option<BlockState>;
    /// `WorldGenLevel.setBlock(pos, state, 2)`: whether it was written (false outside
    /// the region's write zone, as `WorldGenRegion.ensureCanWrite` refuses).
    fn set_block(&mut self, pos: [i32; 3], state: BlockState) -> bool;
    /// `FluidState.isEmpty` at `pos` (false when it cannot be read).
    fn fluid_is_empty(&mut self, pos: [i32; 3]) -> bool;
    /// `WorldGenLevel.getHeight` of the heightmap kind at (x, z).
    fn height(&mut self, kind: HeightmapType, x: i32, z: i32) -> Option<i32>;
    /// `LevelHeightAccessor.getMinY` and `getMaxY` (inclusive), in that order.
    fn build_height(&mut self) -> Option<[i32; 2]>;
    /// `WorldGenLevel.getSeed`.
    fn seed(&mut self) -> Option<i64>;
}

/// A mod's feature: vanilla's `Feature` subclass, whose type a configured feature
/// names as `"type": "modid:thing"`. Implemented once, kept by the game; deterministic
/// and stateless.
pub trait Feature: Send + Sync + 'static {
    /// `Feature.place(FeaturePlaceContext)`: place the feature and answer whether it
    /// placed anything (a placed feature's `count` and `rarity` still apply, and a
    /// `sequence` stops at the first `false`, as for vanilla's).
    fn place(&self, context: &mut dyn FeaturePlaceContext) -> bool;
}

/// A registered feature type, for the game's startup adapter.
pub(crate) struct FeatureTypeInfo {
    pub(crate) id: Box<str>,
    pub(crate) ty: Arc<dyn Feature>,
}

/// Registered feature types, for the hidden game integration boundary.
// hidden: the game's startup adapter reads the registered types; mods declare them through the registrar.
#[doc(hidden)]
pub fn feature_type_declarations() -> Vec<(String, Arc<dyn Feature>)> {
    crate::parts::installed_feature_type_list()
        .iter()
        .map(|info| (info.id.to_string(), info.ty.clone()))
        .collect()
}

/// One obsidian pillar of the main End island (`SpikeFeature.EndSpike`): where it stands, how
/// wide and tall it is, and whether its crystal is caged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: vanilla's `EndSpike` record has exactly these five fields; a mod builds it with a literal
#[derive(horizon_mod_api_macros::Wire)]
pub struct EndSpike {
    /// `EndSpike.getCenterX`: the pillar's centre block x.
    pub center_x: i32,
    /// `EndSpike.getCenterZ`: the pillar's centre block z.
    pub center_z: i32,
    /// `EndSpike.getRadius`: the pillar's radius in blocks.
    pub radius: i32,
    /// `EndSpike.getHeight`: the top of the pillar, the y its crystal stands on minus one.
    pub height: i32,
    /// `EndSpike.isGuarded`: the crystal sits in an iron-bar cage.
    pub guarded: bool,
}

/// The main End island's pillars of the level with world seed `seed` are being decided:
/// `spikes` starts with vanilla's ten and a listener may change it.
#[inline(never)]
pub fn native_end_spikes(
    context: &crate::OwningWorldgen<'_>,
    seed: i64,
    spikes: &mut Vec<EndSpike>,
) {
    crate::dispatch_end_spikes(context, seed, spikes);
}

/// A worldgen feature is about to place at `origin`: `cancel` stops it.
#[inline(never)]
pub fn native_feature_placing(
    context: &crate::OwningWorldgen<'_>,
    feature: &str,
    origin: [i32; 3],
    structures: &[StructureAt],
    cancel: &mut bool,
) {
    crate::dispatch_feature_placing(context, feature, origin, structures, cancel);
}
