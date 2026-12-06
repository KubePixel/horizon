//! Feature types a mod registers in code (`Registrar::register_feature`), handed over once at
//! startup and looked up when a configured feature names one (`{"type": "modid:thing",
//! "config": {...}}`). A decoded one is a node of the feature graph, so every reader of the
//! graph (biome decoration, jigsaw feature elements, bone meal, `sequence`) runs it. It runs on
//! the worldgen worker threads, so a type keeps no mutable state.
use super::{
    DecodeError,
    feature::FeatureWorld,
    placement::{PlacementContext, PlacementQueryError},
    structure::processor::ProcessorRandom,
};
use crate::fluid::FluidKind;
use crate::{heightmap::HeightmapType, registry::BlockRegistry, registry::BlockStateId};
use horizon_core::{nbt::Tag, random::RandomSource};
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

/// What a mod's feature reads and writes: the region the feature places in, as the
/// executable's adapter shows it to the mod.
pub trait ModFeatureWorld {
    /// The block at `pos` in the region.
    fn block_state(&mut self, pos: [i32; 3]) -> Result<BlockStateId, PlacementQueryError>;
    /// `WorldGenLevel.setBlock(pos, state, 2)`: whether the block was written.
    fn set_block(
        &mut self,
        pos: [i32; 3],
        state: BlockStateId,
    ) -> Result<bool, PlacementQueryError>;
    /// Whether the fluid at `pos` is empty.
    fn fluid_is_empty(&mut self, pos: [i32; 3]) -> Result<bool, PlacementQueryError>;
    /// The heightmap's first free height at (x, z).
    fn height(&mut self, kind: HeightmapType, x: i32, z: i32) -> Result<i32, PlacementQueryError>;
    /// The level's minimum y and its maximum y, inclusive.
    fn build_height(&mut self) -> Result<[i32; 2], PlacementQueryError>;
    /// `WorldGenLevel.getSeed`.
    fn seed(&mut self) -> Result<i64, PlacementQueryError>;
}

/// A feature type's engine side: vanilla's `Feature` subclass, as the executable's adapter
/// sees it.
pub trait ModFeatureType: Send + Sync {
    /// Prepare a configured feature's `config` once at load; the game owns the JSON-to-NBT
    /// boundary.
    fn prepare_config(&self, config: &serde_json::Value) -> Result<Arc<Tag>, String>;
    /// `Feature.place`: whether the feature placed anything.
    fn place(
        &self,
        world: &mut dyn ModFeatureWorld,
        registry: &BlockRegistry,
        config: &Arc<Tag>,
        random: &mut dyn ProcessorRandom,
        origin: [i32; 3],
    ) -> Result<bool, PlacementQueryError>;
}

/// The installed feature types, `modid:thing` → type. Set once, before any world opens.
pub type ModFeatureTypes = BTreeMap<String, Arc<dyn ModFeatureType>>;

static TYPES: OnceLock<ModFeatureTypes> = OnceLock::new();
static EMPTY: ModFeatureTypes = BTreeMap::new();

#[cfg(test)]
thread_local! {
    /// The types a test installs, in place of the process-wide table.
    static TEST_TYPES: std::cell::Cell<Option<&'static ModFeatureTypes>> =
        const { std::cell::Cell::new(None) };
}

/// Install the process-wide table once; a second installation keeps the first.
pub fn install_mod_feature_types(types: ModFeatureTypes) -> Result<(), ModFeatureTypes> {
    TYPES.set(types)
}

/// The installed feature types: empty until the executable installs the mods', and a test's
/// own while one is installed.
pub fn mod_feature_types() -> &'static ModFeatureTypes {
    #[cfg(test)]
    if let Some(types) = TEST_TYPES.get() {
        return types;
    }
    TYPES.get().unwrap_or(&EMPTY)
}

#[cfg(test)]
/// Runs `with` over a test's own feature types, as the feature decoder reads them.
pub fn with_test_types<T>(types: &ModFeatureTypes, with: impl FnOnce() -> T) -> T {
    let leaked: &'static ModFeatureTypes = Box::leak(Box::new(types.clone()));
    let prev = TEST_TYPES.replace(Some(leaked));
    let out = with();
    TEST_TYPES.set(prev);
    out
}

/// A configured feature whose type a mod registered.
#[derive(Clone)]
pub struct ModFeature {
    id: Arc<str>,
    ty: Arc<dyn ModFeatureType>,
    config: Arc<Tag>,
}
impl std::fmt::Debug for ModFeature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ModFeature")
            .field("type", &self.id)
            .finish()
    }
}
impl ModFeature {
    /// The feature `json` names, when its type is one a mod registered: `None` for any other
    /// type, so the vanilla decoders go on.
    pub(super) fn decode(kind: &str, json: &str) -> Option<Result<Self, DecodeError>> {
        let ty = mod_feature_types().get(kind)?;
        let decode = || {
            let value: serde_json::Value = serde_json::from_str(json)?;
            let config = value.get("config").cloned().unwrap_or_default();
            let config = ty
                .prepare_config(&if config.is_null() {
                    serde_json::Value::Object(Default::default())
                } else {
                    config
                })
                .map_err(DecodeError::Registry)?;
            Ok(Self {
                id: kind.into(),
                ty: ty.clone(),
                config,
            })
        };
        Some(decode())
    }
    /// The type's id (`modid:thing`).
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn place<W: FeatureWorld + PlacementContext>(
        &self,
        world: &mut W,
        random: &mut impl RandomSource,
        origin: [i32; 3],
    ) -> Result<bool, PlacementQueryError> {
        // Worlds with no block registry (a test fixture's) cannot show states to a mod.
        let registry = world
            .block_registry()
            .ok_or(PlacementQueryError::Unavailable)?;
        self.ty
            .place(&mut WorldRef(world), registry, &self.config, random, origin)
    }
}

/// The level a mod's feature reads: the placement's world. A world error shows the mod as
/// `Unavailable`, as a read outside the region.
pub(super) struct WorldRef<'a, W>(pub(super) &'a mut W);
impl<W: FeatureWorld + PlacementContext> ModFeatureWorld for WorldRef<'_, W> {
    fn block_state(&mut self, pos: [i32; 3]) -> Result<BlockStateId, PlacementQueryError> {
        self.0
            .block(pos)
            .map_err(|_| PlacementQueryError::Unavailable)
    }
    fn set_block(
        &mut self,
        pos: [i32; 3],
        state: BlockStateId,
    ) -> Result<bool, PlacementQueryError> {
        if !self.0.ensure_can_write(pos)? {
            return Ok(false);
        }
        self.0
            .set_block(pos, state, 2)
            .map_err(|_| PlacementQueryError::Unavailable)
    }
    fn fluid_is_empty(&mut self, pos: [i32; 3]) -> Result<bool, PlacementQueryError> {
        Ok(self.0.fluid_state(pos)?.kind() == FluidKind::Empty)
    }
    fn height(&mut self, kind: HeightmapType, x: i32, z: i32) -> Result<i32, PlacementQueryError> {
        self.0.height(kind, x, z)
    }
    fn build_height(&mut self) -> Result<[i32; 2], PlacementQueryError> {
        Ok([self.0.min_y()?, self.0.max_y()?])
    }
    fn seed(&mut self) -> Result<i64, PlacementQueryError> {
        self.0.world_seed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::{
        anchor::WorldGenerationContext,
        feature::FeatureBlocks,
        feature_graph::{FeatureDefinition, PlacedFeatureDefinition},
    };
    use horizon_core::random::LegacyRandom;
    use std::collections::HashMap;

    /// Writes stone `height` blocks up from the origin, and draws one number.
    struct Pillar;
    impl ModFeatureType for Pillar {
        fn prepare_config(&self, config: &serde_json::Value) -> Result<Arc<Tag>, String> {
            horizon_core::json_nbt::json_to_tag(config)
                .map(Arc::new)
                .map_err(|e| e.to_string())
        }
        fn place(
            &self,
            world: &mut dyn ModFeatureWorld,
            _: &BlockRegistry,
            config: &Arc<Tag>,
            random: &mut dyn ProcessorRandom,
            origin: [i32; 3],
        ) -> Result<bool, PlacementQueryError> {
            let height = match config.get("height") {
                // JSON numbers convert to the narrowest NBT integer.
                Some(Tag::Byte(h)) => i32::from(*h),
                Some(Tag::Short(h)) => i32::from(*h),
                Some(Tag::Int(h)) => *h,
                _ => return Ok(false),
            };
            random.int(100);
            let mut placed = false;
            for dy in 0..height {
                placed |=
                    world.set_block([origin[0], origin[1] + dy, origin[2]], BlockStateId(1))?;
            }
            Ok(placed)
        }
    }

    struct World(HashMap<[i32; 3], BlockStateId>, &'static BlockRegistry);
    impl FeatureWorld for World {
        type Error = ();
        fn block(&mut self, p: [i32; 3]) -> Result<BlockStateId, ()> {
            Ok(self.0.get(&p).copied().unwrap_or(BlockStateId(0)))
        }
        fn set_block(&mut self, p: [i32; 3], s: BlockStateId, _: i32) -> Result<bool, ()> {
            self.0.insert(p, s);
            Ok(true)
        }
    }
    impl PlacementContext for World {
        fn block_registry(&self) -> Option<&'static BlockRegistry> {
            Some(self.1)
        }
        fn generation(&self) -> crate::worldgen::anchor::WorldGenerationContext {
            WorldGenerationContext::new(0, 64, 8)
        }
        fn min_y(&mut self) -> Result<i32, PlacementQueryError> {
            Ok(0)
        }
        fn height(&mut self, _: HeightmapType, _: i32, _: i32) -> Result<i32, PlacementQueryError> {
            Ok(8)
        }
    }

    fn registry() -> &'static BlockRegistry {
        let names = ["minecraft:air", "minecraft:stone"];
        Box::leak(Box::new(
            BlockRegistry::from_nbt(&Tag::compound([
                ("DataVersion", Tag::Int(crate::DATA_VERSION)),
                (
                    "states",
                    Tag::List(
                        names
                            .iter()
                            .map(|n| Tag::compound([("id", Tag::String((*n).into()))]))
                            .collect(),
                    ),
                ),
                (
                    "defaults",
                    Tag::Compound(
                        names
                            .iter()
                            .enumerate()
                            .map(|(i, n)| ((*n).into(), Tag::Int(i as i32)))
                            .collect(),
                    ),
                ),
            ]))
            .unwrap(),
        ))
    }

    fn blocks() -> FeatureBlocks {
        FeatureBlocks {
            air: BlockStateId(0),
            stone: BlockStateId(1),
            cobblestone: BlockStateId(1),
            end_stone: BlockStateId(1),
            obsidian: BlockStateId(1),
        }
    }

    /// A configured feature naming a mod's type decodes with its `config` and runs the mod's
    /// code inside a placed feature's modifiers, drawing from the shared random in order.
    #[test]
    fn a_configured_feature_naming_a_mod_type_runs_it() {
        let types: ModFeatureTypes = BTreeMap::from([(
            "testmod:pillar".to_owned(),
            Arc::new(Pillar) as Arc<dyn ModFeatureType>,
        )]);
        let placed = r#"{"feature":{"type":"testmod:pillar","config":{"height":3}},
            "placement":[{"type":"minecraft:count","count":2}]}"#;
        let mut world = World(HashMap::new(), registry());
        let mut random = LegacyRandom::new(11);
        let mut twin = LegacyRandom::new(11);
        let placed_ok = with_test_types(&types, || {
            let feature = PlacedFeatureDefinition::from_json(placed).unwrap();
            feature
                .place(&mut world, &mut random, [4, 1, 5], blocks())
                .unwrap()
        });
        assert!(placed_ok);
        for dy in 1..4 {
            assert_eq!(world.0.get(&[4, dy, 5]), Some(&BlockStateId(1)));
        }
        assert_eq!(world.0.len(), 3);
        // count 2 draws nothing itself; each run draws one `int(100)` of its own.
        twin.next_int_bound(100).unwrap();
        twin.next_int_bound(100).unwrap();
        assert_eq!(random.next_long(), twin.next_long());
        // A type no mod registered is still refused.
        assert!(FeatureDefinition::from_json(r#"{"type":"testmod:pillar"}"#).is_err());
    }

    /// A world with no block registry shows a mod nothing to build with, so the feature
    /// fails as an unavailable query instead of placing blind.
    #[test]
    fn a_world_without_a_registry_cannot_run_a_mod_feature() {
        struct Bare;
        impl FeatureWorld for Bare {
            type Error = ();
            fn block(&mut self, _: [i32; 3]) -> Result<BlockStateId, ()> {
                Ok(BlockStateId(0))
            }
            fn set_block(&mut self, _: [i32; 3], _: BlockStateId, _: i32) -> Result<bool, ()> {
                Ok(true)
            }
        }
        impl PlacementContext for Bare {
            fn generation(&self) -> WorldGenerationContext {
                WorldGenerationContext::new(0, 64, 8)
            }
            fn min_y(&mut self) -> Result<i32, PlacementQueryError> {
                Ok(0)
            }
            fn height(
                &mut self,
                _: HeightmapType,
                _: i32,
                _: i32,
            ) -> Result<i32, PlacementQueryError> {
                Ok(8)
            }
        }
        let types: ModFeatureTypes = BTreeMap::from([(
            "testmod:pillar".to_owned(),
            Arc::new(Pillar) as Arc<dyn ModFeatureType>,
        )]);
        let feature = with_test_types(&types, || {
            FeatureDefinition::from_json(r#"{"type":"testmod:pillar","config":{"height":1}}"#)
                .unwrap()
        });
        let mut random = LegacyRandom::new(1);
        let result = feature.place(&mut Bare, &mut random, [0, 0, 0], blocks());
        assert!(matches!(
            result,
            Err(
                crate::worldgen::feature_graph::FeatureExecutionError::Query(
                    PlacementQueryError::Unavailable
                )
            )
        ));
    }

    /// A block state provider naming a mod's type decodes with its config and answers from the
    /// mod's code, drawing from the feature's random and reading the region.
    #[test]
    fn a_state_provider_naming_a_mod_type_runs_it() {
        use crate::worldgen::{
            mod_tree_parts::{ModStateProviderType, ModTreeParts, with_test_parts},
            state_provider::{BlockStateProvider, StateProviderBindings},
        };
        use std::collections::BTreeSet;
        /// Stone above stone (read from the region), the config's air otherwise.
        struct StoneOnStone;
        impl ModStateProviderType for StoneOnStone {
            fn prepare_config(&self, config: &serde_json::Value) -> Result<Arc<Tag>, String> {
                horizon_core::json_nbt::json_to_tag(config)
                    .map(Arc::new)
                    .map_err(|e| e.to_string())
            }
            fn state(
                &self,
                world: &mut dyn ModFeatureWorld,
                _: &BlockRegistry,
                config: &Arc<Tag>,
                random: &mut dyn ProcessorRandom,
                pos: [i32; 3],
            ) -> Result<Option<BlockStateId>, PlacementQueryError> {
                random.int(10);
                if config.get("never").is_some() {
                    return Ok(None);
                }
                let below = world.block_state([pos[0], pos[1] - 1, pos[2]])?;
                Ok(Some(if below == BlockStateId(1) {
                    BlockStateId(1)
                } else {
                    BlockStateId(0)
                }))
            }
        }
        let mut parts = ModTreeParts::default();
        parts
            .providers
            .insert("testmod:stone_on_stone".into(), Arc::new(StoneOnStone));
        let registry = registry();
        let bindings =
            StateProviderBindings::new(registry, BTreeSet::new(), &BTreeMap::new()).unwrap();
        let mut world = World(HashMap::from([([0, 63, 0], BlockStateId(1))]), registry);
        let mut random = LegacyRandom::new(3);
        let mut twin = LegacyRandom::new(3);
        with_test_parts(&parts, || {
            let provider =
                BlockStateProvider::from_json(r#"{"type":"testmod:stone_on_stone"}"#, &bindings)
                    .unwrap();
            assert_eq!(
                provider
                    .get_state(&mut world, &mut random, [0, 64, 0])
                    .unwrap(),
                BlockStateId(1)
            );
            assert_eq!(
                provider
                    .get_state(&mut world, &mut random, [5, 64, 5])
                    .unwrap(),
                BlockStateId(0)
            );
            let never = BlockStateProvider::from_json(
                r#"{"type":"testmod:stone_on_stone","never":1}"#,
                &bindings,
            )
            .unwrap();
            // No state: `getState` answers the block that is already there.
            assert_eq!(
                never
                    .get_state(&mut world, &mut random, [0, 63, 0])
                    .unwrap(),
                BlockStateId(1)
            );
        });
        for _ in 0..3 {
            twin.next_int_bound(10).unwrap();
        }
        assert_eq!(random.next_long(), twin.next_long());
        assert!(
            BlockStateProvider::from_json(r#"{"type":"testmod:stone_on_stone"}"#, &bindings)
                .is_err()
        );
    }
}
