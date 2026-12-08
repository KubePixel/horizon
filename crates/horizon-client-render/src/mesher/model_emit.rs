//! Block model emitters native mods register (`register_block_model_emitters`, Fabric's
//! `FabricBlockStateModelPart.emitQuads` with a `QuadEmitter`): asked on the meshing workers for
//! each block they serve as its section meshes, their quads go into that section's mesh beside or
//! in place of the block's baked quads. Quads are checked and budgeted as section geometry's are.
use super::{
    MeshTables, Mesher, SectionMesh, Tints,
    mod_geometry::{self, Batch, Budget},
    mod_tint::Region,
};
use horizon_world::registry::{BlockRegistry, BlockStateId};
use mod_api::{BlockAndTintGetter, BlockModelEmitter, SectionGeometryContext, SectionQuad};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

/// A mod's emitter, and whether it has panicked (then it is asked no more) or had its quads
/// refused (logged once).
pub(super) struct Emitter {
    emitter: Arc<dyn BlockModelEmitter>,
    failed: AtomicBool,
    refused: AtomicBool,
}

impl Emitter {
    /// Holds `emitter`, enabled.
    pub(super) fn new(emitter: Arc<dyn BlockModelEmitter>) -> Self {
        Self {
            emitter,
            failed: AtomicBool::new(false),
            refused: AtomicBool::new(false),
        }
    }
}

static REGISTERED: OnceLock<BTreeMap<String, Arc<Emitter>>> = OnceLock::new();

/// Keeps the native mods' block model emitters by block id, once, before the resources first
/// load; every mesh table build binds them to its states. False when already set.
pub fn register_block_model_emitters(
    emitters: BTreeMap<String, Arc<dyn BlockModelEmitter>>,
) -> bool {
    REGISTERED
        .set(
            emitters
                .into_iter()
                .map(|(block, emitter)| (block, Arc::new(Emitter::new(emitter))))
                .collect(),
        )
        .is_ok()
}

/// Whether any emitter is registered: the tables then need the game-prepared block states.
pub fn has_block_model_emitters() -> bool {
    REGISTERED.get().is_some_and(|e| !e.is_empty())
}

impl MeshTables {
    /// Binds `emitters` (by block id) to `registry`'s states. They need the game-prepared states
    /// ([`MeshTables::apply_tint_layers`] or the table build sets them); without them, or for an
    /// unknown block, an emitter is logged and left out.
    pub(super) fn apply_block_model_emitters(
        &mut self,
        registry: &BlockRegistry,
        emitters: &BTreeMap<String, Arc<Emitter>>,
    ) {
        self.block_emitters = Vec::new();
        if emitters.is_empty() {
            return;
        }
        if self.mod_tints.values.is_none() {
            log::warn!("Horizon: block model emitters need game-prepared block states; left out");
            return;
        }
        let mut found = std::collections::BTreeSet::new();
        let mut bound = vec![None; registry.len()];
        for (id, slot) in bound.iter_mut().enumerate() {
            let Some(state) = registry.state(BlockStateId(id as u32)) else {
                continue;
            };
            if let Some(emitter) = emitters.get(&state.name) {
                found.insert(state.name.as_str());
                *slot = Some(emitter.clone());
            }
        }
        for block in emitters.keys().filter(|b| !found.contains(b.as_str())) {
            log::warn!("Horizon: a block model emitter names {block}, which no block is");
        }
        if !found.is_empty() {
            self.block_emitters = bound;
        }
    }

    /// Binds what [`register_block_model_emitters`] kept, if anything.
    pub(super) fn apply_registered_block_model_emitters(&mut self, registry: &BlockRegistry) {
        if let Some(emitters) = REGISTERED.get() {
            self.apply_block_model_emitters(registry, emitters);
        }
    }
}

/// What an emitter is handed: the section's level and a batch whose quads it places from the
/// block's lowest corner.
struct Context<'a> {
    level: &'a dyn BlockAndTintGetter,
    batch: Batch<'a>,
    /// The block's lowest corner in the section.
    corner: [f32; 3],
}

impl SectionGeometryContext for Context<'_> {
    fn level(&self) -> &dyn BlockAndTintGetter {
        self.level
    }

    fn add(&mut self, sprite: &str, mut quad: SectionQuad) -> bool {
        for corner in &mut quad.positions {
            for (c, o) in corner.iter_mut().zip(self.corner) {
                *c += o;
            }
        }
        self.batch.add(sprite, quad)
    }

    fn remaining(&self) -> u32 {
        self.batch.remaining()
    }
}

/// Asks the emitter of state `id`, if it has one, for the block at `world` (cell `cell` of the
/// section `tints` is set up for) and adds its quads to `out`. Whether the block's baked quads
/// are drawn too: true without an emitter, and when its quads were refused or it panicked.
pub(super) fn emit(
    mesher: &Mesher<'_>,
    tints: &mut Tints<'_>,
    out: &mut SectionMesh,
    id: u32,
    world: [i32; 3],
    cell: [i32; 3],
) -> bool {
    let tables = mesher.tables;
    let Some(Some(emitter)) = tables.block_emitters.get(id as usize) else {
        return true;
    };
    let Some(values) = tables.mod_tints.values.as_ref() else {
        return true;
    };
    if emitter.failed.load(Ordering::Relaxed) {
        return true;
    }
    let region = Region {
        tables,
        tints: RefCell::new(tints),
        nether: mesher.nether_shading,
    };
    let mut budget = Budget::left_after(out);
    let mut context = Context {
        level: &region,
        batch: Batch::new(
            &mesher.render.sprite_layers,
            &mut budget,
            &mod_geometry::IN_FLIGHT,
        ),
        corner: cell.map(|c| c as f32),
    };
    let asked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        emitter
            .emitter
            .emit(&mut context, world, &values.states[id as usize])
    }));
    let mut batch = context.batch;
    let Ok(keep_baked) = asked else {
        batch.refuse(String::new());
        if !emitter.failed.swap(true, Ordering::Relaxed) {
            log::warn!("Horizon: a block model emitter panicked; it is asked no more");
        }
        return true;
    };
    if let Some(why) = &batch.refused {
        if !emitter.refused.swap(true, Ordering::Relaxed) {
            log::warn!("Horizon: block model quads for the block at {world:?} were refused: {why}");
        }
        return true;
    }
    for staged in &batch.staged {
        mod_geometry::emit(mesher, &staged.quad, staged.layer, out);
    }
    keep_baked
}
