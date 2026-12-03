//! The client's per-position model data (`docs/design/mod-api/model-data.md`, slices 2 and 3).
//!
//! A mod block entity's `block_model_data` answer is canonicalised by the mod's property registry
//! and kept here, per section, as an immutable `Arc<ModelDataSection>`: an update builds a new one,
//! so a meshing job that captured the old one at dispatch is unaffected. A level with no model data
//! holds no entry at all, and a mesh job then captures nothing.

use crate::fast_hash::{FxHashMap, FxHashSet};
use mod_api::{ModelData, ModelPropertyRegistry};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

/// Most encoded bytes of model data one section holds.
pub const MAX_SECTION_BYTES: usize = 64 * 1024;

static PROPERTIES: OnceLock<ModelPropertyRegistry> = OnceLock::new();

/// Keeps the mods' model properties for the process; the first call wins. An empty registry is
/// not kept: with no property no block entity has model data, and the game skips all of it.
pub fn install_properties(registry: ModelPropertyRegistry) {
    if !registry.is_empty() {
        let _ = PROPERTIES.set(registry);
    }
}

/// The mods' model properties, None when no mod registered one.
pub fn properties() -> Option<&'static ModelPropertyRegistry> {
    PROPERTIES.get()
}

static DATA_MODELS: OnceLock<Vec<mod_api::DataModel>> = OnceLock::new();
static SELECTORS: OnceLock<
    std::collections::BTreeMap<String, Arc<crate::models::catalog::data_models::NativeSelector>>,
> = OnceLock::new();

/// Keeps the mods' declarative data models for the process (`register_data_models`); the first
/// call wins. Every resource load binds them to its standalone models.
pub fn install_data_models(models: Vec<mod_api::DataModel>) {
    let _ = DATA_MODELS.set(models);
}

/// Keeps the native mods' model selectors for the process (`register_model_selectors`); the
/// first call wins.
pub fn install_selectors(
    selectors: std::collections::BTreeMap<String, Arc<dyn mod_api::ModelSelector>>,
) {
    let wrap = |(block, selector): (String, Arc<dyn mod_api::ModelSelector>)| {
        (
            block,
            Arc::new(crate::models::catalog::data_models::NativeSelector::new(
                selector,
            )),
        )
    };
    let _ = SELECTORS.set(selectors.into_iter().map(wrap).collect());
}

/// The mods' declarative data models and native selectors.
pub fn data_models() -> (
    &'static [mod_api::DataModel],
    Option<
        &'static std::collections::BTreeMap<
            String,
            Arc<crate::models::catalog::data_models::NativeSelector>,
        >,
    >,
) {
    (
        DATA_MODELS.get().map_or(&[], Vec::as_slice),
        SELECTORS.get(),
    )
}

/// How many `ModelDataRegion`s mesh jobs captured, for the tests of the zero-cost path.
pub static CAPTURES: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    /// [`CAPTURES`] for the calling thread alone, which a test running beside others can trust.
    pub static THREAD_CAPTURES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Where a section lives: (chunk x, section index from the level's bottom, chunk z), the key of
/// `World::dirty_sections`.
pub type SectionKey = (i32, i32, i32);

/// The index of a block in its section, `y << 8 | z << 4 | x`.
pub fn cell(x: i32, y: i32, z: i32) -> u16 {
    (((y & 15) << 8) | ((z & 15) << 4) | (x & 15)) as u16
}

/// What the block at a position answered for one fluid (`should_display_fluid_overlay_at`,
/// `should_hide_adjacent_fluid_face_at`): the answer replaces the per-state table's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FluidAnswer {
    /// Whether the fluid's side toward the block uses the fluid's overlay sprite.
    pub overlay: bool,
    /// Bit `1 << direction` set when the block hides the face the fluid draws toward it,
    /// `direction` pointing from the fluid to the block.
    pub hidden: u8,
}

/// The model data of one section: sorted by cell, immutable.
#[derive(Clone, Debug, Default)]
pub struct ModelDataSection {
    cells: Vec<(u16, ModelData)>,
    bytes: usize,
    /// Aux light (`block_aux_light`): the cells that give off extra block light, sorted, 1 to 15.
    aux: Vec<(u16, u8)>,
    /// Positional fluid answers, sorted by (cell, `FluidKind::tick_id`).
    fluid: Vec<(u16, u16, FluidAnswer)>,
    /// Positional dynamic tint values (`block_dynamic_tint_values`), sorted by cell, non-empty lists.
    tints: Vec<(u16, Arc<[u32]>)>,
}

impl ModelDataSection {
    /// The data at `cell`.
    pub fn get(&self, cell: u16) -> Option<&ModelData> {
        self.cells
            .binary_search_by_key(&cell, |c| c.0)
            .ok()
            .map(|i| &self.cells[i].1)
    }

    /// How many positions hold data.
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    /// Whether no position holds data or aux light.
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
            && self.aux.is_empty()
            && self.fluid.is_empty()
            && self.tints.is_empty()
    }

    /// The fluid answers of `cell`, by fluid id.
    fn fluid_answers(&self, cell: u16) -> &[(u16, u16, FluidAnswer)] {
        let lo = self.fluid.partition_point(|f| f.0 < cell);
        let hi = self.fluid.partition_point(|f| f.0 <= cell);
        &self.fluid[lo..hi]
    }

    /// The aux light level at `cell`.
    pub fn aux(&self, cell: u16) -> Option<u8> {
        self.aux
            .binary_search_by_key(&cell, |c| c.0)
            .ok()
            .map(|i| self.aux[i].1)
    }
}

/// The 3x3 columns' worth of sections a mesh job reads, captured at dispatch: the sections
/// of the job's own column and its eight neighbours at the job's section height and one above and
/// below (the three a block's model can read across a face).
#[derive(Clone, Debug, Default)]
pub struct ModelDataRegion {
    /// `[dz + 1][dx + 1]` columns, each the sections at heights `sy - 1..=sy + 1`.
    sections: [[[Option<Arc<ModelDataSection>>; 3]; 3]; 3],
    /// The section the region was captured for, its chunk x and z and its height.
    origin: SectionKey,
    /// The level's lowest block Y.
    min_y: i32,
    /// Whether any captured section holds fluid answers or tint values, so the mesher tests one
    /// flag per section instead of searching.
    has_fluid: bool,
    has_tints: bool,
}

impl ModelDataRegion {
    fn section_at(&self, x: i32, y: i32, z: i32) -> Option<&ModelDataSection> {
        let (ox, oy, oz) = self.origin;
        let (dx, dy, dz) = ((x >> 4) - ox, ((y - self.min_y) >> 4) - oy, (z >> 4) - oz);
        if !(-1..=1).contains(&dx) || !(-1..=1).contains(&dy) || !(-1..=1).contains(&dz) {
            return None;
        }
        self.sections[(dz + 1) as usize][(dx + 1) as usize][(dy + 1) as usize].as_deref()
    }

    /// The model data at block `(x, y, z)`, None outside the region or where none is set.
    pub fn get(&self, x: i32, y: i32, z: i32) -> Option<&ModelData> {
        self.section_at(x, y, z)?.get(cell(x, y, z))
    }

    /// Whether the region holds any positional fluid answer.
    pub fn has_fluid_answers(&self) -> bool {
        self.has_fluid
    }

    /// The block at `(x, y, z)`'s answer for the fluid with `FluidKind::tick_id` `fluid`, None
    /// where the block gave none.
    pub fn fluid(&self, x: i32, y: i32, z: i32, fluid: u16) -> Option<FluidAnswer> {
        let answers = self.section_at(x, y, z)?.fluid_answers(cell(x, y, z));
        answers.iter().find(|a| a.1 == fluid).map(|a| a.2)
    }

    /// Whether the region holds any positional tint values.
    pub fn has_tint_values(&self) -> bool {
        self.has_tints
    }

    /// The dynamic tint values the block at `(x, y, z)` gave, by tint index.
    pub fn tint_values(&self, x: i32, y: i32, z: i32) -> Option<&[u32]> {
        let section = self.section_at(x, y, z)?;
        let cell = cell(x, y, z);
        let i = section.tints.binary_search_by_key(&cell, |c| c.0).ok()?;
        Some(&section.tints[i].1)
    }

    /// The section the region was captured for: chunk x, section height, chunk z.
    pub fn origin(&self) -> SectionKey {
        self.origin
    }

    /// The level's lowest block Y.
    pub fn min_y(&self) -> i32 {
        self.min_y
    }

    /// Calls `f` with the block position and level of every aux light source in the region.
    pub fn for_each_aux(&self, mut f: impl FnMut([i32; 3], u8)) {
        let (ox, oy, oz) = self.origin;
        for (dz, row) in self.sections.iter().enumerate() {
            for (dx, column) in row.iter().enumerate() {
                for (dy, section) in column.iter().enumerate() {
                    let Some(section) = section else { continue };
                    let base = [
                        (ox + dx as i32 - 1) * 16,
                        self.min_y + (oy + dy as i32 - 1) * 16,
                        (oz + dz as i32 - 1) * 16,
                    ];
                    for &(cell, level) in &section.aux {
                        let cell = i32::from(cell);
                        f(
                            [
                                base[0] + (cell & 15),
                                base[1] + (cell >> 8),
                                base[2] + (cell >> 4 & 15),
                            ],
                            level,
                        );
                    }
                }
            }
        }
    }

    /// Whether the region holds nothing at all.
    pub fn is_empty(&self) -> bool {
        self.sections
            .iter()
            .flatten()
            .flatten()
            .all(Option::is_none)
    }
}

/// A level's model data, and the block entities that asked for a new answer this tick.
#[derive(Debug, Default)]
pub struct ModelDataStore {
    sections: FxHashMap<SectionKey, Arc<ModelDataSection>>,
    requests: FxHashSet<(i32, i32, i32)>,
}

impl ModelDataStore {
    /// Whether any section holds data: a mesh job captures a region only then.
    pub fn has_model_data(&self) -> bool {
        !self.sections.is_empty()
    }

    /// The data at block `(x, y, z)` of a level whose lowest block is `min_y`.
    pub fn get(&self, x: i32, y: i32, z: i32, min_y: i32) -> Option<&ModelData> {
        self.sections
            .get(&(x >> 4, (y - min_y) >> 4, z >> 4))?
            .get(cell(x, y, z))
    }

    /// Whether the block at `(x, y, z)` holds model data, aux light, fluid answers or tint values.
    pub fn holds(&self, x: i32, y: i32, z: i32, min_y: i32) -> bool {
        let Some(s) = self.sections.get(&(x >> 4, (y - min_y) >> 4, z >> 4)) else {
            return false;
        };
        let cell = cell(x, y, z);
        s.get(cell).is_some()
            || s.aux(cell).is_some()
            || !s.fluid_answers(cell).is_empty()
            || s.tints.binary_search_by_key(&cell, |c| c.0).is_ok()
    }

    /// Stores `data` at the block (None clears it) and says whether the stored value changed.
    /// Past [`MAX_SECTION_BYTES`] a section refuses the position's data (logged once) and the
    /// position is cleared instead.
    pub fn set(&mut self, x: i32, y: i32, z: i32, min_y: i32, data: Option<ModelData>) -> bool {
        static WARNED: AtomicBool = AtomicBool::new(false);
        let key = (x >> 4, (y - min_y) >> 4, z >> 4);
        let cell = cell(x, y, z);
        let old = self.sections.get(&key);
        let at = old.map(|s| s.cells.binary_search_by_key(&cell, |c| c.0));
        let current = match (old, at) {
            (Some(s), Some(Ok(i))) => Some(&s.cells[i].1),
            _ => None,
        };
        let data = data.filter(|d| !d.is_empty());
        if current == data.as_ref() {
            return false;
        }
        let mut next = old.map_or_else(ModelDataSection::default, |s| (**s).clone());
        if let Some(Ok(i)) = at {
            next.bytes -= next.cells[i].1.encoded_len();
            next.cells.remove(i);
        }
        let mut data = data;
        if let Some(d) = &data
            && next.bytes + d.encoded_len() > MAX_SECTION_BYTES
        {
            if !WARNED.swap(true, Ordering::Relaxed) {
                log::warn!(
                    "model data: section {key:?} is past {MAX_SECTION_BYTES} bytes, dropping"
                );
            }
            data = None;
        }
        if let Some(d) = data {
            let i = next
                .cells
                .binary_search_by_key(&cell, |c| c.0)
                .unwrap_or_else(|i| i);
            next.bytes += d.encoded_len();
            next.cells.insert(i, (cell, d));
        }
        if next.is_empty() {
            self.sections.remove(&key);
        } else {
            self.sections.insert(key, Arc::new(next));
        }
        true
    }

    /// The aux light level of the block at `(x, y, z)`.
    pub fn aux(&self, x: i32, y: i32, z: i32, min_y: i32) -> Option<u8> {
        self.sections
            .get(&(x >> 4, (y - min_y) >> 4, z >> 4))?
            .aux(cell(x, y, z))
    }

    /// Stores the aux light `level` of the block (None or 0 clears it, above 15 is 15) and says
    /// whether the stored value changed.
    pub fn set_aux(&mut self, x: i32, y: i32, z: i32, min_y: i32, level: Option<u8>) -> bool {
        let level = level.map(|l| l.min(15)).filter(|&l| l > 0);
        if self.aux(x, y, z, min_y) == level {
            return false;
        }
        let key = (x >> 4, (y - min_y) >> 4, z >> 4);
        let cell = cell(x, y, z);
        let mut next = self
            .sections
            .get(&key)
            .map_or_else(Default::default, |s| (**s).clone());
        match (next.aux.binary_search_by_key(&cell, |c| c.0), level) {
            (Ok(i), Some(l)) => next.aux[i].1 = l,
            (Ok(i), None) => {
                next.aux.remove(i);
            }
            (Err(i), Some(l)) => next.aux.insert(i, (cell, l)),
            (Err(_), None) => {}
        }
        if next.is_empty() {
            self.sections.remove(&key);
        } else {
            self.sections.insert(key, Arc::new(next));
        }
        true
    }

    /// Stores what the block at `(x, y, z)` answered for each fluid (sorted by fluid id; an empty
    /// slice clears them) and says whether the stored answers changed.
    pub fn set_fluid(
        &mut self,
        (x, y, z): (i32, i32, i32),
        min_y: i32,
        answers: &[(u16, FluidAnswer)],
    ) -> bool {
        let key = (x >> 4, (y - min_y) >> 4, z >> 4);
        let cell = cell(x, y, z);
        let same = self.sections.get(&key).map_or(answers.is_empty(), |s| {
            let held = s.fluid_answers(cell);
            held.len() == answers.len() && held.iter().zip(answers).all(|(h, a)| (h.1, h.2) == *a)
        });
        if same {
            return false;
        }
        self.edit(key, |next| {
            next.fluid.retain(|f| f.0 != cell);
            let at = next.fluid.partition_point(|f| f.0 < cell);
            next.fluid
                .splice(at..at, answers.iter().map(|&(id, a)| (cell, id, a)));
        });
        true
    }

    /// Stores the dynamic tint values the block at `(x, y, z)` gave (empty clears them) and says
    /// whether they changed.
    pub fn set_tint_values(
        &mut self,
        (x, y, z): (i32, i32, i32),
        min_y: i32,
        values: &[u32],
    ) -> bool {
        let key = (x >> 4, (y - min_y) >> 4, z >> 4);
        let cell = cell(x, y, z);
        let held = self.sections.get(&key).and_then(|s| {
            let i = s.tints.binary_search_by_key(&cell, |c| c.0).ok()?;
            Some(&s.tints[i].1)
        });
        if held.map_or(&[][..], |h| &h[..]) == values {
            return false;
        }
        self.edit(key, |next| {
            match (
                next.tints.binary_search_by_key(&cell, |c| c.0),
                values.is_empty(),
            ) {
                (Ok(i), true) => {
                    next.tints.remove(i);
                }
                (Ok(i), false) => next.tints[i].1 = values.into(),
                (Err(i), false) => next.tints.insert(i, (cell, values.into())),
                (Err(_), true) => {}
            }
        });
        true
    }

    /// Rebuilds section `key` as a copy `f` edits, dropping it when nothing is left.
    fn edit(&mut self, key: SectionKey, f: impl FnOnce(&mut ModelDataSection)) {
        let mut next = self
            .sections
            .get(&key)
            .map_or_else(Default::default, |s| (**s).clone());
        f(&mut next);
        if next.is_empty() {
            self.sections.remove(&key);
        } else {
            self.sections.insert(key, Arc::new(next));
        }
    }

    /// Drops every section of chunk column `(cx, cz)` (the chunk unloaded).
    pub fn remove_column(&mut self, cx: i32, cz: i32) {
        if !self.sections.is_empty() {
            self.sections.retain(|k, _| (k.0, k.2) != (cx, cz));
        }
    }

    /// The section `key`, shared with whoever captures it.
    pub fn section(&self, key: SectionKey) -> Option<Arc<ModelDataSection>> {
        self.sections.get(&key).cloned()
    }

    /// The region a job meshing section `key` reads; the empty region (no clones, nothing counted)
    /// while the store holds no data.
    pub fn capture(&self, key: SectionKey, min_y: i32) -> ModelDataRegion {
        let mut region = ModelDataRegion {
            origin: key,
            min_y,
            ..Default::default()
        };
        if self.sections.is_empty() {
            return region;
        }
        CAPTURES.fetch_add(1, Ordering::Relaxed);
        THREAD_CAPTURES.with(|c| c.set(c.get() + 1));
        for dz in -1..=1 {
            for dx in -1..=1 {
                for dy in -1..=1 {
                    let section = self.section((key.0 + dx, key.1 + dy, key.2 + dz));
                    if let Some(s) = &section {
                        region.has_fluid |= !s.fluid.is_empty();
                        region.has_tints |= !s.tints.is_empty();
                    }
                    region.sections[(dz + 1) as usize][(dx + 1) as usize][(dy + 1) as usize] =
                        section;
                }
            }
        }
        region
    }

    /// Notes that the block entity at `pos` should be asked for its data at the end of the tick.
    pub fn request(&mut self, pos: (i32, i32, i32)) {
        self.requests.insert(pos);
    }

    /// The positions asked since the last call, in a stable order.
    pub fn take_requests(&mut self) -> Vec<(i32, i32, i32)> {
        let mut out: Vec<_> = self.requests.drain().collect();
        out.sort_unstable();
        out
    }

    /// Whether anything waits for an answer.
    pub fn has_requests(&self) -> bool {
        !self.requests.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{ModelEntry, ModelProperty, ModelPropertyType, ModelValue};

    fn data(bits: u32) -> ModelData {
        let mut r = ModelPropertyRegistry::default();
        r.register(ModelProperty {
            id: "t:sides".into(),
            ty: ModelPropertyType::Bits,
            neighbour_visible: true,
        })
        .unwrap();
        r.build(vec![ModelEntry {
            property: "t:sides".into(),
            value: ModelValue::Bits(bits),
        }])
        .unwrap()
    }

    #[test]
    fn store_is_copy_on_write_and_reports_changes() {
        let mut store = ModelDataStore::default();
        assert!(!store.has_model_data());
        assert!(store.set(1, 70, 2, -64, Some(data(3))));
        assert!(
            !store.set(1, 70, 2, -64, Some(data(3))),
            "equal data is no change"
        );
        let key = (0, (70 + 64) >> 4, 0);
        let held = store.section(key).unwrap();
        assert!(store.set(1, 70, 2, -64, Some(data(5))));
        assert_eq!(
            held.get(cell(1, 70, 2)),
            Some(&data(3)),
            "a captured section keeps its data"
        );
        assert_eq!(store.get(1, 70, 2, -64), Some(&data(5)));
        assert!(store.set(1, 70, 2, -64, None));
        assert!(
            !store.has_model_data(),
            "an emptied section leaves no entry"
        );
        assert!(!store.set(1, 70, 2, -64, None));
    }

    #[test]
    fn aux_light_is_copy_on_write_clamped_and_keeps_the_section_alive() {
        let mut store = ModelDataStore::default();
        assert!(store.set_aux(1, 70, 2, -64, Some(40)), "clamped to 15");
        assert_eq!(store.aux(1, 70, 2, -64), Some(15));
        assert!(!store.set_aux(1, 70, 2, -64, Some(15)));
        let held = store.section((0, (70 + 64) >> 4, 0)).unwrap();
        assert!(store.set_aux(1, 70, 2, -64, Some(9)));
        assert_eq!(held.aux(cell(1, 70, 2)), Some(15), "a captured section keeps its level");
        let mut seen = Vec::new();
        store
            .capture((0, (70 + 64) >> 4, 0), -64)
            .for_each_aux(|pos, level| seen.push((pos, level)));
        assert_eq!(seen, vec![([1, 70, 2], 9)]);
        assert!(store.set_aux(1, 70, 2, -64, Some(0)), "0 clears it");
        assert!(!store.has_model_data(), "an emptied section leaves no entry");
    }

    #[test]
    fn a_section_refuses_data_past_its_byte_budget() {
        let mut store = ModelDataStore::default();
        // Bags of the largest size: 256 bytes each.
        let big = {
            let mut r = ModelPropertyRegistry::default();
            for i in 0..4 {
                r.register(ModelProperty {
                    id: format!("t:s{i}"),
                    ty: ModelPropertyType::Str,
                    neighbour_visible: true,
                })
                .unwrap();
            }
            r.build(
                (0..4)
                    .map(|i| ModelEntry {
                        property: format!("t:s{i}"),
                        value: ModelValue::Str("x".repeat(61)),
                    })
                    .collect(),
            )
            .unwrap()
        };
        assert_eq!(big.encoded_len(), 256);
        for i in 0..300 {
            store.set(i & 15, (i >> 4) & 15, i >> 8, 0, Some(big.clone()));
        }
        // 64 KiB / 256 B = 256 bags fit; the rest are refused.
        let section = store.section((0, 0, 0)).unwrap();
        assert_eq!(section.len(), 256);
    }

    #[test]
    fn capture_counts_only_a_non_empty_store() {
        let mut store = ModelDataStore::default();
        let before = THREAD_CAPTURES.with(|c| c.get());
        assert!(store.capture((0, 0, 0), 0).is_empty());
        assert_eq!(THREAD_CAPTURES.with(|c| c.get()), before);
        store.set(17, 5, 3, 0, Some(data(1)));
        let region = store.capture((0, 0, 0), 0);
        assert_eq!(THREAD_CAPTURES.with(|c| c.get()), before + 1);
        assert_eq!(
            region.get(17, 5, 3),
            Some(&data(1)),
            "a neighbour column is in the region"
        );
        assert_eq!(region.get(40, 5, 3), None, "outside the 3x3 is not");
    }
}
