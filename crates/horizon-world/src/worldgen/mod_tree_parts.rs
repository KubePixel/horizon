//! Tree parts a mod registers in code, handed over once at startup: the trunk placer, foliage
//! placer and block state provider types a configured tree names (`"type": "modid:thing"`). A
//! decoded one is a node of the tree or provider, so every reader sees it. It runs on the
//! worldgen worker threads, so a type keeps no mutable state.
use super::{mod_features::ModFeatureWorld, structure::processor::ProcessorRandom};
use crate::{
    registry::BlockRegistry, registry::BlockStateId, worldgen::placement::PlacementQueryError,
};
use horizon_core::nbt::Tag;
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

/// What a mod's trunk or foliage placer reads and writes while a tree grows, as the
/// executable's adapter shows it to the mod. A failed write or read the mod cannot recover from
/// stays with the tree, which raises it once the mod has answered.
pub trait ModTreeWorld {
    /// The block at `pos`.
    fn block_state(&mut self, pos: [i32; 3]) -> Result<BlockStateId, PlacementQueryError>;
    /// `TreeFeature.validTreePos` for the block at `pos`.
    fn valid_tree_pos(&mut self, pos: [i32; 3]) -> Result<bool, PlacementQueryError>;
    /// `TrunkPlacer.placeLog`; false outside a trunk placer.
    fn place_log(&mut self, pos: [i32; 3]) -> Result<bool, PlacementQueryError>;
    /// `TrunkPlacer.placeLogIfFree`; nothing outside a trunk placer.
    fn place_log_if_free(&mut self, pos: [i32; 3]) -> Result<(), PlacementQueryError>;
    /// `TrunkPlacer.placeBelowTrunkBlock`; nothing outside a trunk placer.
    fn place_below_trunk(&mut self, pos: [i32; 3]) -> Result<(), PlacementQueryError>;
    /// `FoliagePlacer.tryPlaceLeaf`.
    fn place_leaf(&mut self, pos: [i32; 3]) -> Result<bool, PlacementQueryError>;
    /// The foliage placer's `offset` provider, sampled; 0 outside a foliage placer.
    fn sample_foliage_offset(&mut self) -> Result<i32, PlacementQueryError>;
    /// The tree's random.
    fn random(&mut self) -> &mut dyn ProcessorRandom;
}

/// A crown a mod's trunk placer answers: `FoliagePlacer.FoliageAttachment`.
#[derive(Clone, Copy, Debug)]
pub struct ModAttachment {
    pub pos: [i32; 3],
    pub radius_offset: i32,
    pub double_trunk: bool,
}

/// A trunk placer type's engine side: vanilla's `TrunkPlacer` subclass.
pub trait ModTrunkType: Send + Sync {
    /// Prepare the placer's definition once at load; the game owns the JSON-to-NBT boundary.
    fn prepare_config(&self, config: &serde_json::Value) -> Result<Arc<Tag>, String>;
    /// `TrunkPlacer.placeTrunk`.
    fn place_trunk(
        &self,
        world: &mut dyn ModTreeWorld,
        registry: &BlockRegistry,
        config: &Arc<Tag>,
        tree_height: i32,
        origin: [i32; 3],
    ) -> Result<Vec<ModAttachment>, PlacementQueryError>;
}

/// A foliage placer type's engine side: vanilla's `FoliagePlacer` subclass.
pub trait ModFoliageType: Send + Sync {
    /// Prepare the placer's definition once at load; the game owns the JSON-to-NBT boundary.
    fn prepare_config(&self, config: &serde_json::Value) -> Result<Arc<Tag>, String>;
    /// `FoliagePlacer.foliageHeight`.
    fn foliage_height(
        &self,
        world: &mut dyn ModTreeWorld,
        registry: &BlockRegistry,
        config: &Arc<Tag>,
        tree_height: i32,
    ) -> Result<i32, PlacementQueryError>;
    /// `FoliagePlacer.createFoliage`.
    #[allow(clippy::too_many_arguments)]
    fn create_foliage(
        &self,
        world: &mut dyn ModTreeWorld,
        registry: &BlockRegistry,
        config: &Arc<Tag>,
        tree_height: i32,
        attachment: ModAttachment,
        foliage_height: i32,
        leaf_radius: i32,
    ) -> Result<(), PlacementQueryError>;
}

/// A block state provider type's engine side: vanilla's `BlockStateProvider` subclass.
pub trait ModStateProviderType: Send + Sync {
    /// Prepare the provider's definition once at load; the game owns the JSON-to-NBT boundary.
    fn prepare_config(&self, config: &serde_json::Value) -> Result<Arc<Tag>, String>;
    /// `BlockStateProvider.getOptionalState`.
    fn state(
        &self,
        world: &mut dyn ModFeatureWorld,
        registry: &BlockRegistry,
        config: &Arc<Tag>,
        random: &mut dyn ProcessorRandom,
        pos: [i32; 3],
    ) -> Result<Option<BlockStateId>, PlacementQueryError>;
}

/// The installed tree part types, each `modid:thing` → type. Set once, before any world opens.
#[derive(Default, Clone)]
pub struct ModTreeParts {
    pub trunks: BTreeMap<String, Arc<dyn ModTrunkType>>,
    pub foliage: BTreeMap<String, Arc<dyn ModFoliageType>>,
    pub providers: BTreeMap<String, Arc<dyn ModStateProviderType>>,
}

static PARTS: OnceLock<ModTreeParts> = OnceLock::new();
static EMPTY: OnceLock<ModTreeParts> = OnceLock::new();

#[cfg(test)]
thread_local! {
    /// The parts a test installs, in place of the process-wide table.
    static TEST_PARTS: std::cell::Cell<Option<&'static ModTreeParts>> =
        const { std::cell::Cell::new(None) };
}

/// Install the process-wide table once; a second installation keeps the first.
pub fn install_mod_tree_parts(parts: ModTreeParts) -> Result<(), ModTreeParts> {
    PARTS.set(parts)
}

/// The installed parts: empty until the executable installs the mods', and a test's own while
/// one is installed.
pub fn mod_tree_parts() -> &'static ModTreeParts {
    #[cfg(test)]
    if let Some(parts) = TEST_PARTS.get() {
        return parts;
    }
    PARTS
        .get()
        .unwrap_or_else(|| EMPTY.get_or_init(ModTreeParts::default))
}

#[cfg(test)]
/// Runs `with` over a test's own tree parts, as the tree and provider decoders read them.
pub fn with_test_parts<T>(parts: &ModTreeParts, with: impl FnOnce() -> T) -> T {
    let leaked: &'static ModTreeParts = Box::leak(Box::new(parts.clone()));
    let prev = TEST_PARTS.replace(Some(leaked));
    let out = with();
    TEST_PARTS.set(prev);
    out
}

/// A mod's trunk placer with the definition that named it.
#[derive(Clone)]
pub struct ModTrunk {
    pub(super) ty: Arc<dyn ModTrunkType>,
    pub(super) config: Arc<Tag>,
}
impl std::fmt::Debug for ModTrunk {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ModTrunk").finish_non_exhaustive()
    }
}
/// A mod's foliage placer with the definition that named it.
#[derive(Clone)]
pub struct ModFoliage {
    pub(super) ty: Arc<dyn ModFoliageType>,
    pub(super) config: Arc<Tag>,
}
impl std::fmt::Debug for ModFoliage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ModFoliage").finish_non_exhaustive()
    }
}
/// A mod's state provider with the definition that named it.
#[derive(Clone)]
pub struct ModStateProvider {
    pub(super) ty: Arc<dyn ModStateProviderType>,
    pub(super) config: Arc<Tag>,
}
impl std::fmt::Debug for ModStateProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ModStateProvider").finish_non_exhaustive()
    }
}

impl ModTrunk {
    /// The placer `json` defines when `kind` is a type a mod registered; `None` otherwise.
    pub(super) fn decode(kind: &str, json: &str) -> Option<Result<Self, super::DecodeError>> {
        let ty = mod_tree_parts().trunks.get(kind)?;
        Some(
            prepare(json, |value| ty.prepare_config(value)).map(|config| Self {
                ty: ty.clone(),
                config,
            }),
        )
    }
}
impl ModFoliage {
    /// The placer `json` defines when `kind` is a type a mod registered; `None` otherwise.
    pub(super) fn decode(kind: &str, json: &str) -> Option<Result<Self, super::DecodeError>> {
        let ty = mod_tree_parts().foliage.get(kind)?;
        Some(
            prepare(json, |value| ty.prepare_config(value)).map(|config| Self {
                ty: ty.clone(),
                config,
            }),
        )
    }
}
impl ModStateProvider {
    /// The provider `json` defines when `kind` is a type a mod registered; `None` otherwise.
    pub(super) fn decode(kind: &str, json: &str) -> Option<Result<Self, super::DecodeError>> {
        let ty = mod_tree_parts().providers.get(kind)?;
        Some(
            prepare(json, |value| ty.prepare_config(value)).map(|config| Self {
                ty: ty.clone(),
                config,
            }),
        )
    }
}

fn prepare(
    json: &str,
    prepare: impl FnOnce(&serde_json::Value) -> Result<Arc<Tag>, String>,
) -> Result<Arc<Tag>, super::DecodeError> {
    let value: serde_json::Value = serde_json::from_str(json)?;
    prepare(&value).map_err(super::DecodeError::Registry)
}
