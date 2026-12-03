//! Models picked from a position's model data (docs/design/mod-api/model-data.md, slices 4 and 5):
//! a declarative table (`register_data_models`, evaluated here, so wasm mods have it too) or a
//! native mod's pure selector (`register_model_selectors`). Both answer baked slots of standalone
//! models; the mesher asks only for a block that has one, at a position that has model data, and
//! remembers each answer per block state and data for the section.
use super::*;
use crate::fast_hash::FxHashMap;
use mod_api::{
    DataCondition, DataModel, ModelData, ModelPropertyId, ModelPropertyRegistry, ModelSelector,
    ModelValue,
};
use std::hash::{Hash, Hasher};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

enum Test {
    Always,
    Bit(ModelPropertyId, u32),
    Equals(ModelPropertyId, ModelValue),
}

impl Test {
    fn holds(&self, data: &ModelData) -> bool {
        match self {
            Self::Always => true,
            Self::Bit(id, bit) => {
                matches!(data.get(*id), Some(ModelValue::Bits(bits)) if bits >> bit & 1 != 0)
            }
            Self::Equals(id, value) => data.get(*id) == Some(value),
        }
    }
}

/// A native selector with the flag that disables it after it panics (as a failed section geometry
/// renderer is): the blocks it serves then draw their blockstate models.
pub struct NativeSelector {
    selector: Arc<dyn ModelSelector>,
    failed: AtomicBool,
}

impl NativeSelector {
    /// Holds `selector`, enabled.
    pub fn new(selector: Arc<dyn ModelSelector>) -> Self {
        Self {
            selector,
            failed: AtomicBool::new(false),
        }
    }
}

enum Selector {
    Rules(Box<[(Test, u32)]>),
    Native(Arc<str>, Arc<NativeSelector>),
}

/// The answers of one mesh, by block state and the hash of its model data.
#[derive(Default)]
pub struct DataMemo(FxHashMap<(u32, u64), Option<smallvec::SmallVec<[u32; 8]>>>);

impl DataMemo {
    /// Forgets every answer: a memo lives for one section, so a reload cannot leave a stale one.
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

/// The per-block selectors of a catalog, by state id; empty when no mod registered any.
#[derive(Default)]
pub(super) struct DataSelectors {
    states: Vec<Option<Arc<Selector>>>,
    /// How many times a selector was evaluated, not answered from a memo.
    evaluations: AtomicUsize,
}

impl StateModels {
    /// Whether any block picks its models from model data: the mesher reads model data only then.
    pub fn has_data_selectors(&self) -> bool {
        !self.data_selectors.states.is_empty()
    }

    /// Binds the mods' data-driven models to this catalog's standalone models, over `registry`'s
    /// states: `models` (declarative) and `native` (a later or native one for a block replaces
    /// a declarative one). An unknown block, model or property is logged and left out. Call it
    /// after the standalone models are baked, at every resource load.
    pub fn apply_data_models(
        &mut self,
        registry: &BlockRegistry,
        properties: &ModelPropertyRegistry,
        models: &[DataModel],
        native: &BTreeMap<String, Arc<NativeSelector>>,
    ) {
        let mut by_block: BTreeMap<Arc<str>, Arc<Selector>> = BTreeMap::new();
        for model in models {
            let mut parts = Vec::new();
            for part in &model.parts {
                let Some(slot) = self.standalone_slot(&part.model) else {
                    log::warn!(
                        "Horizon: data model of {}: standalone model {} is not loaded; part left out",
                        model.block,
                        part.model
                    );
                    continue;
                };
                let id = |name: &str| {
                    let id = properties.id_of(name);
                    if id.is_none() {
                        log::warn!(
                            "Horizon: data model of {}: unknown property {name}; part left out",
                            model.block
                        );
                    }
                    id
                };
                let test = match &part.when {
                    DataCondition::Always => Some(Test::Always),
                    DataCondition::BitSet { property, bit } if *bit < 32 => {
                        id(property).map(|id| Test::Bit(id, *bit))
                    }
                    DataCondition::BitSet { property, bit } => {
                        log::warn!(
                            "Horizon: data model of {}: bit {bit} of {property} is not 0 to 31",
                            model.block
                        );
                        None
                    }
                    DataCondition::Equals { property, value } => {
                        id(property).map(|id| Test::Equals(id, value.clone()))
                    }
                };
                parts.extend(test.map(|test| (test, slot)));
            }
            by_block.insert(
                model.block.as_str().into(),
                Arc::new(Selector::Rules(parts.into())),
            );
        }
        for (block, selector) in native {
            let name: Arc<str> = block.as_str().into();
            by_block.insert(
                name.clone(),
                Arc::new(Selector::Native(name, selector.clone())),
            );
        }
        let mut states = Vec::new();
        for i in 0..registry.len() {
            let Some(state) = registry.state(BlockStateId(i as u32)) else {
                continue;
            };
            if let Some(selector) = by_block.get(state.name.as_str()) {
                states.resize(registry.len(), None);
                states[i] = Some(selector.clone());
            }
        }
        for block in by_block.keys() {
            if registry.default_state(block).is_none() {
                log::warn!("Horizon: data model: unknown block {block}");
            }
        }
        self.data_selectors = DataSelectors {
            states,
            evaluations: AtomicUsize::new(0),
        };
    }

    /// How many times a selector was evaluated rather than answered from a memo.
    pub fn data_evaluations(&self) -> usize {
        self.data_selectors.evaluations.load(Ordering::Relaxed)
    }

    /// Registers `name` as another id for the model baked for `state`: a test's stand-in for a
    /// baked standalone model.
    #[cfg(test)]
    pub(crate) fn alias_standalone(&mut self, name: &str, state: BlockStateId) -> bool {
        let Some(Some(slot)) = self.single_models.get(state.0 as usize).copied() else {
            return false;
        };
        self.standalone.insert(name.to_owned(), slot);
        true
    }

    /// [`Self::select_by_data`] without a memo, as a list: for tests and tools.
    pub fn data_slots(&self, state: BlockStateId, data: &ModelData) -> Option<Vec<u32>> {
        let mut slots: smallvec::SmallVec<[u32; 8]> = smallvec::SmallVec::new();
        self.select_by_data(state, data, &mut DataMemo::default(), &mut slots)
            .then(|| slots.to_vec())
    }

    /// The slots of the models `state` draws for `data` into `out` (cleared first), from `memo`
    /// or by evaluating its selector once per distinct data. False, with `out` unspecified, when
    /// the state has no selector or its native selector has failed: use the blockstate's models.
    pub fn select_by_data<A: smallvec::Array<Item = u32>>(
        &self,
        state: BlockStateId,
        data: &ModelData,
        memo: &mut DataMemo,
        out: &mut smallvec::SmallVec<A>,
    ) -> bool {
        let Some(Some(selector)) = self.data_selectors.states.get(state.0 as usize) else {
            return false;
        };
        if let Selector::Native(_, native) = &**selector
            && native.failed.load(Ordering::Relaxed)
        {
            return false;
        }
        let mut hasher = crate::fast_hash::FxHasher::default();
        data.hash(&mut hasher);
        // shortcut: a 64-bit hash stands for the data; a collision of two bags of one block in
        // one section would draw one's models for the other, at odds of about 2^-64 per pair.
        let key = (state.0, hasher.finish());
        let answer = memo.0.entry(key).or_insert_with(|| {
            self.data_selectors
                .evaluations
                .fetch_add(1, Ordering::Relaxed);
            match &**selector {
                Selector::Rules(rules) => Some(
                    rules
                        .iter()
                        .filter(|(test, _)| test.holds(data))
                        .map(|(_, slot)| *slot)
                        .collect(),
                ),
                Selector::Native(block, native) => {
                    let registry = crate::model_data::properties()?;
                    let entries = data.to_entries(registry);
                    let asked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        native.selector.select(block, &entries)
                    }));
                    match asked {
                        Ok(ids) => Some(
                            ids.iter()
                                .filter_map(|id| self.standalone_slot(id))
                                .collect(),
                        ),
                        Err(_) => {
                            native.failed.store(true, Ordering::Relaxed);
                            log::error!(
                                "Horizon: the model selector of {block} panicked; it is disabled \
                                 and the block draws its blockstate model"
                            );
                            None
                        }
                    }
                }
            }
        });
        out.clear();
        match answer {
            Some(slots) => {
                out.extend(slots.iter().copied());
                true
            }
            None => false,
        }
    }
}
