//! Callbacks into the executable for hooks fired while a feature generates: on
//! the worldgen workers, and on the server thread when a sapling grows. No game
//! is at hand there, so a hook gets the server's [`WorldgenContext`] instead.
use crate::{
    native_load_context::WorldgenContext, registry::BlockStateId, worldgen::structure::Rotation,
};
use std::sync::{Arc, OnceLock, PoisonError, RwLock};

/// The random of the feature that asks a mod, as the mod draws from it: its
/// draws fall between the feature's own, in call order, so the same seed gives
/// the same world.
pub trait WorldgenRandom {
    /// `nextInt(bound)`; 0 for a bound below 1.
    fn next_int_bound(&mut self, bound: i32) -> i32;
    /// `nextLong`.
    fn next_long(&mut self) -> i64;
    /// `nextFloat`.
    fn next_float(&mut self) -> f32;
    /// `nextDouble`.
    fn next_double(&mut self) -> f64;
    /// `nextBoolean`.
    fn next_boolean(&mut self) -> bool;
}

/// What a mod's ground provider reads while the tree decorator asks it for
/// one ground position: the region being decorated, the decorator's own random
/// (vanilla's `TreeDecorator.Context.random()`, so draws keep vanilla's order)
/// and the decorator's own provider.
pub trait GroundAccess: WorldgenRandom {
    /// The block at `pos` in the region being decorated.
    fn block_state(&mut self, pos: [i32; 3]) -> BlockStateId;
    /// The decorator's own provider at `pos` (`BlockStateProvider.getOptionalState`),
    /// drawing from the same random: None where it places nothing.
    fn decorator_state(&mut self, pos: [i32; 3]) -> Option<BlockStateId>;
}

/// What the `on_tree_grow` parts read while a trunk placer asks them for the
/// block under its trunk: the region the tree grows in and the tree's own random
/// (`TrunkPlacer.placeBelowTrunkBlock`'s).
pub trait TreeGrowAccess: WorldgenRandom {
    /// The block at `pos` in the region the tree grows in; None where it cannot
    /// be read, an error the trunk placer reports once the parts answered.
    fn block_state(&mut self, pos: [i32; 3]) -> Option<BlockStateId>;
}

/// A ground provider a mod put in place of the tree decorator's own, as the
/// executable's adapter hands it over. `Send + Sync` because neighbouring
/// chunks decorate at once on worker threads.
pub trait ModGroundProvider: Send + Sync {
    /// The state to place at `pos`, or None to try the next position down the
    /// column (`AlterGroundEvent.StateProvider.getState`).
    fn state_at(&self, access: &mut dyn GroundAccess, pos: [i32; 3]) -> Option<BlockStateId>;
}

/// The tree whose ground `AlterGroundDecorator.place` alters: the decorator
/// context's lists (`TreeDecorator.Context`), each sorted by Y, and the
/// positions it places around (`TreeFeature.getLowestTrunkOrRootOfTree`).
pub struct AlterGroundTree<'a> {
    pub logs: &'a [[i32; 3]],
    pub leaves: &'a [[i32; 3]],
    pub roots: &'a [[i32; 3]],
    /// Never empty: the decorator fires nothing for a tree without them.
    pub positions: &'a [[i32; 3]],
}

/// A structure start a set is about to place: `structure_start_check` may refuse it.
pub struct StartCheck<'a> {
    /// The structure (`minecraft:mineshaft`).
    pub structure: &'a str,
    /// The structure set that chose it (`minecraft:mineshafts`).
    pub set: &'a str,
    /// The start chunk.
    pub chunk: horizon_core::position::ChunkPos,
    /// The generator's world seed.
    pub seed: i64,
}

/// A template placement, for `structure_template_placing` and `structure_template_placed`.
pub struct TemplatePlacement<'a> {
    /// The id the template loaded under; empty for one read from elsewhere.
    pub template: &'a str,
    /// The position `placeInWorld` places it at.
    pub origin: [i32; 3],
    pub rotation: Rotation,
    pub mirror: crate::worldgen::structure::Mirror,
    /// The box the whole template fills once placed.
    pub bounds: horizon_core::bounding_box::BoundingBox,
}

/// One jigsaw piece of a start whose pools just expanded.
pub struct PoolPieceInfo<'a> {
    /// `single`, `list`, `feature`, `empty` or `other`.
    pub kind: &'a str,
    /// The element's template id (a single element's; empty otherwise).
    pub template: &'a str,
    /// The element's `processors` as written: a list id or an inline list, as JSON.
    pub processors: String,
    /// A feature element's placed feature id; empty otherwise.
    pub feature: &'a str,
    /// `rigid` or `terrain_matching`.
    pub projection: &'a str,
    pub position: [i32; 3],
    pub rotation: Rotation,
    pub bounds: horizon_core::bounding_box::BoundingBox,
}

/// One start a generating chunk refers to that reaches a position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructureReach {
    /// The structure's id.
    pub structure: String,
    /// Whether the start's box holds the position.
    pub in_box: bool,
    /// Whether one of the start's pieces, as placed, holds it.
    pub in_piece: bool,
}

/// A feature about to place, for `feature_placing`.
pub struct FeaturePlacing<'a> {
    /// The feature's type id (`minecraft:lake`).
    pub feature: &'a str,
    /// Where it places.
    pub origin: [i32; 3],
    /// The starts reaching `origin`, read from the generating region when a mod asks.
    pub structures: &'a mut dyn FnMut() -> Vec<StructureReach>,
}

/// Feature-generation hooks, installed before any world opens.
pub struct NativeWorldgenHooks {
    /// `alter_ground`: leaves `provider` None to keep the decorator's own.
    pub alter_ground: fn(&AlterGroundTree<'_>, &mut Option<Arc<dyn ModGroundProvider>>),
    /// `on_tree_grow`: the block the parts place under a growing trunk at `pos`,
    /// `Some(None)` for none, or None to leave it to the tree's own
    /// `below_trunk_provider`.
    #[allow(clippy::option_option)]
    pub on_tree_grow: fn(&mut dyn TreeGrowAccess, [i32; 3]) -> Option<Option<BlockStateId>>,
    /// `rotate`: the state a template places at `pos` for `state`, already mirrored, turned
    /// by `rotation`, starting from `table`, the game's own turned state.
    pub rotate: fn(BlockStateId, [i32; 3], Rotation, BlockStateId) -> BlockStateId,
    /// `can_survive`: the parts' answer for `state` at `pos`, `Some` replacing the block's own
    /// `canSurvive` rule, `None` leaving it to vanilla. Pure: no random, no writes.
    pub can_survive: fn(BlockStateId, [i32; 3], &mut Option<bool>),
    /// `may_place_on`: the parts' answer for the plant `state` standing on `ground` at
    /// `ground_pos`, `Some` replacing the plant's own `mayPlaceOn` rule. Pure, as `can_survive`.
    pub may_place_on: fn(BlockStateId, BlockStateId, [i32; 3], &mut Option<bool>),
    /// `can_sustain_plant`: the parts of the soil `ground` at `ground_pos` answer for the plant
    /// `state` above it, `Some` replacing the plant's own `mayPlaceOn` rule. Asked before
    /// `may_place_on`, as the live game asks it. Pure, as `can_survive`.
    pub can_sustain_plant: fn(BlockStateId, BlockStateId, [i32; 3], &mut Option<bool>),
    /// `end_spikes`: a mod's change to the main island's pillars for the level with this world
    /// seed, which starts as vanilla's ten.
    pub end_spikes: fn(i64, &mut Vec<crate::worldgen::end_spike::EndSpike>),
    /// Runs one feature, whose Part lookups read the tables the server published
    /// when it started: a feature that started before a `/reload` finishes with
    /// the tables it started with.
    pub feature: fn(&mut dyn FnMut()),
}

static HOOKS: OnceLock<NativeWorldgenHooks> = OnceLock::new();
static CONTEXT: RwLock<Option<Arc<WorldgenContext>>> = RwLock::new(None);

/// Install the process-wide callbacks once; a second installation keeps the first.
pub fn install(hooks: NativeWorldgenHooks) -> Result<(), NativeWorldgenHooks> {
    HOOKS.set(hooks)
}

/// Publish the server's context for the features it generates from now on,
/// replacing the one before. Called where the server starts or reloads its
/// resources.
pub fn publish_context(context: Arc<WorldgenContext>) {
    *CONTEXT.write().unwrap_or_else(PoisonError::into_inner) = Some(context);
}

/// The context the server published last; None before a server published one.
pub fn context() -> Option<Arc<WorldgenContext>> {
    CONTEXT
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// The provider mods put in place of the decorator's own for `tree`, or None
/// to keep the decorator's own.
pub(crate) fn alter_ground(tree: &AlterGroundTree<'_>) -> Option<Arc<dyn ModGroundProvider>> {
    let hooks = HOOKS.get()?;
    let mut provider = None;
    (hooks.alter_ground)(tree, &mut provider);
    provider
}

/// The block the parts of the block at `pos` place under a growing trunk:
/// `Some(None)` for none, or None to leave it to the tree's own provider.
#[allow(clippy::option_option)]
pub(crate) fn on_tree_grow(
    access: &mut dyn TreeGrowAccess,
    pos: [i32; 3],
) -> Option<Option<BlockStateId>> {
    (HOOKS.get()?.on_tree_grow)(access, pos)
}

/// The state the parts of `state`'s block place at `pos` for `state` turned by `rotation`,
/// starting from the game's own `table`; `table` before the hooks are installed.
pub(crate) fn rotate(
    state: BlockStateId,
    pos: [i32; 3],
    rotation: Rotation,
    table: BlockStateId,
) -> BlockStateId {
    match HOOKS.get() {
        Some(hooks) => (hooks.rotate)(state, pos, rotation, table),
        None => table,
    }
}

/// The parts' `canSurvive` answer for `state` at `pos`: `Some` replaces the block's own rule,
/// `None` leaves it to the table this call reads; nothing before the callbacks are installed.
pub(crate) fn can_survive(state: BlockStateId, pos: [i32; 3]) -> Option<bool> {
    let hooks = HOOKS.get()?;
    let mut survives = None;
    (hooks.can_survive)(state, pos, &mut survives);
    survives
}

/// The parts' `mayPlaceOn` answer for the plant `state` on `ground` at `ground_pos`: `Some`
/// replaces the plant's own rule, `None` leaves it to the table this call reads.
pub(crate) fn may_place_on(
    state: BlockStateId,
    ground: BlockStateId,
    ground_pos: [i32; 3],
) -> Option<bool> {
    let hooks = HOOKS.get()?;
    let mut may = None;
    (hooks.may_place_on)(state, ground, ground_pos, &mut may);
    may
}

/// The parts of the soil `ground`'s answer for the plant `state` above it at `ground_pos`:
/// `Some` replaces the plant's own rule, `None` leaves it to the table this call reads.
pub(crate) fn can_sustain_plant(
    state: BlockStateId,
    ground: BlockStateId,
    ground_pos: [i32; 3],
) -> Option<bool> {
    let hooks = HOOKS.get()?;
    let mut sustains = None;
    (hooks.can_sustain_plant)(state, ground, ground_pos, &mut sustains);
    sustains
}

/// The pillars the mods leave `spikes`, vanilla's for the seed, of the main island; unchanged
/// before the callbacks are installed.
pub(crate) fn end_spikes(seed: i64, spikes: &mut Vec<crate::worldgen::end_spike::EndSpike>) {
    if let Some(hooks) = HOOKS.get() {
        (hooks.end_spikes)(seed, spikes);
    }
}

/// Run one feature with the Part tables published when it started.
pub(crate) fn feature<T>(place: impl FnOnce() -> T) -> T {
    let Some(hooks) = HOOKS.get() else {
        return place();
    };
    let mut place = Some(place);
    let mut placed = None;
    (hooks.feature)(&mut || placed = place.take().map(|place| place()));
    match (placed, place) {
        (Some(placed), _) => placed,
        // The callback did not run it: run it here, with the tables at hand.
        (None, Some(place)) => place(),
        (None, None) => unreachable!("a feature that ran has a result"),
    }
}

/// Structure hooks: fired while a start is chosen and a template places, on the worldgen
/// workers and the server thread, installed before any world opens.
pub struct StructureHooks {
    /// `structure_start_check`: false refuses the start.
    pub structure_start_check: fn(&StartCheck<'_>) -> bool,
    /// `structure_template_placing`: false stops the template from placing.
    pub template_placing: fn(&TemplatePlacement<'_>) -> bool,
    /// `structure_template_placed`.
    pub template_placed: fn(&TemplatePlacement<'_>),
    /// `jigsaw_pool_expanded`: the start `structure` made in `chunk`.
    pub pool_expanded: fn(&str, horizon_core::position::ChunkPos, &[PoolPieceInfo<'_>]),
    /// `feature_placing`: false stops the feature from placing.
    pub feature_placing: fn(&mut FeaturePlacing<'_>) -> bool,
}

static STRUCTURE_HOOKS: OnceLock<StructureHooks> = OnceLock::new();

/// Install the structure callbacks once; a second installation keeps the first.
pub fn install_structure_hooks(hooks: StructureHooks) -> Result<(), StructureHooks> {
    STRUCTURE_HOOKS.set(hooks)
}

/// Whether mods let `start` be placed; true before the callbacks are installed.
pub(crate) fn structure_start_allowed(start: &StartCheck<'_>) -> bool {
    STRUCTURE_HOOKS
        .get()
        .is_none_or(|hooks| (hooks.structure_start_check)(start))
}

/// Whether mods let the template place; true before the callbacks are installed.
pub(crate) fn template_may_place(placement: &TemplatePlacement<'_>) -> bool {
    STRUCTURE_HOOKS
        .get()
        .is_none_or(|hooks| (hooks.template_placing)(placement))
}

/// Tell mods the template placed.
pub(crate) fn template_placed(placement: &TemplatePlacement<'_>) {
    if let Some(hooks) = STRUCTURE_HOOKS.get() {
        (hooks.template_placed)(placement);
    }
}

/// Tell mods the jigsaw start `structure` made in `chunk` has these pieces.
pub(crate) fn pool_expanded(
    structure: &str,
    chunk: horizon_core::position::ChunkPos,
    pieces: &[PoolPieceInfo<'_>],
) {
    if let Some(hooks) = STRUCTURE_HOOKS.get() {
        (hooks.pool_expanded)(structure, chunk, pieces);
    }
}

/// Whether mods let the feature place; true before the callbacks are installed.
pub(crate) fn feature_may_place(placing: &mut FeaturePlacing<'_>) -> bool {
    STRUCTURE_HOOKS
        .get()
        .is_none_or(|hooks| (hooks.feature_placing)(placing))
}
