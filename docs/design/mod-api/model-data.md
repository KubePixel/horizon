# Design: model data, face hiding, aux light and dynamic tints

Design for the last block-rendering rows of NeoForge parity in
[neoforge-extensions.md](neoforge-extensions.md): `IBlockExtension.getModelData`,
`hidesNeighborFace`, `supportsExternalFaceHiding`, `IBlockGetterExtension.getModelData` and
`getAuxLightManager` (both overloads), `ILevelExtension.getModelDataManager`,
`IBlockEntityExtension.requestModelDataUpdate` and `getModelData`, and
`IClientBlockExtensions.collectDynamicTintValues`, and the positional forms of `shouldDisplayFluidOverlay`
and `shouldHideAdjacentFluidFace` (slice 10). Implementation status is per slice in section 4. It supersedes the
ModelData parts of [baked-models.md](baked-models.md) (which put evaluation on the owner thread behind
a Wire recipe system and refused worker callbacks) for the per-position case, and reuses its
generation and budget rules. Constraints it builds on: [section-meshing.md](section-meshing.md),
[mesh-visibility.md](mesh-visibility.md), [part-instance-state.md](part-instance-state.md).

Sources: NeoForge's public model guide (docs.neoforged.net, "Models", "Block State Definitions",
labelled 26.1) says only that a block entity returns model data from `getModelData`, calls
`requestModelDataUpdate` to have it synced to the client, and that a `BlockStateModel`'s `collectParts`
reads it through `BlockAndTintGetter.getModelData(pos)` to choose parts. It does not cover
`ModelProperty` or builder details, refresh threading, `hidesNeighborFace`, aux light or dynamic tints;
the javadoc was not reachable. Everything below about those is the author's reading of the method names
and the rows, and is marked **unverified** where it matters. No NeoForge or Mojang source was read.

## 1. What each feature does

**Model data.** A block entity hands the renderer a small immutable bag of typed properties for its
position. The model that draws the block reads the bag when it picks its parts: a pipe model reads which
sides are connected, a facade model reads the block it imitates. The bag exists because blockstate
properties are a small, registry-sized space and a block entity's appearance is not.
`getModelData(state, level, pos)` on the block is the hook a block can use to supplement the entity's
answer; `IBlockGetterExtension.getModelData(pos)` is how a model (or anything holding a
`BlockAndTintGetter`) reads it; `ILevelExtension.getModelDataManager` is the per-level store holding the
latest bags by position.

**requestModelDataUpdate and the entity's getModelData.** `getModelData` is the entity's answer, computed
on the client from its own fields. `requestModelDataUpdate` is the invalidation: "my answer changed,
recompute it and remesh my section". Without it nothing changes, since a block entity data packet alone
does not mark a section dirty. The manager refreshes off the render path (**unverified** exact timing).

**hidesNeighborFace and supportsExternalFaceHiding.** Two-sided face culling. Vanilla asks only whether
the neighbour's facing side occludes a face. `hidesNeighborFace` lets the block next to a face say "I
hide the face that neighbour draws toward me", given the level, both states and the direction, so
connected-glass or facade blocks can cull at their own seam. `supportsExternalFaceHiding(state)` is the
cheap gate: a state answers true only if it wants to be asked, and the renderer calls
`hidesNeighborFace` only for those. Per face, per neighbour pair, at mesh time.

**Aux light manager.** A per-chunk store of extra light sources that are not blockstates (a position and
a level, owned by block entities, not saved, rebuilt on load). The light engine reads them as additional
emitters, so a machine can glow without changing its blockstate. `getAuxLightManager(BlockPos)` returns
the manager of the chunk holding the position, `getAuxLightManager(ChunkPos)` that of a chunk
(**unverified**: whether it reaches skylight, or only block light as the name suggests).

**collectDynamicTintValues.** A block's tint indices resolve to one colour per (state, position) at mesh
time. A dynamic tint is a colour the model reads from a list of per-position values; the method fills an
int list for a state at a position (**unverified**: whether values can change without a remesh).

## 2. How Horizon's mesher works and why the answers do not fit

### Today's pipeline

- A section is meshed on a pool worker by `Mesher::mesh_reusing`
  (`crates/horizon-client-render/src/mesher.rs`, ~2520) through `streaming/mesh_job.rs::mesh_section`.
  Inputs: the 3x3 chunk `Region` (`[[Option<Arc<Chunk>>; 3]; 3]`, `mesher.rs:3413`), the shared
  `Arc<WorkerContext>` (`streaming.rs:1454`: `MeshTables`, `hidden_states`, `part_tables`, `light`,
  assets) and `MeshSettings`. The worker holds no `World`, no block entities, no mod handle.
- `Padded::fill` (`mesher.rs:1673`) unpacks block ids and light into one dense padded array; every later
  query is `pad.blocks[cell + OFFSETS[d]]`. Per cell there is only a state id and a light value.
- Per-state tables: `Info` (`mesher.rs:954`) and `MeshTables` (`:1016`: `info`, `solid`, `full_faces`,
  `ao_info`, `mod_tints`). `hidden_states` (state id to bool) is applied by rewriting padded ids to air
  (`:2597`). `PartTables` (`mesher/part_tables.rs`) is the pattern for "mod answers become tables the
  worker reads": one answer per (state, fluid), built on the client thread by `resolve_part_tables`
  (`game/modding/native_part_tables.rs`) beside `refresh_render_visibility`.
- Model choice: `catalog.model_slots_at_small(state, world_pos, &mut slots)`
  (`models/catalog.rs:767`) returns baked slot indices; single-model states are one table read, others
  use a position-seeded random (`position_seed`). The inputs are exactly (state, position).
- Neighbour culling (`mesher.rs` ~2705-2790): each model's `CullFlags` (`models/catalog.rs:142`) say which
  directions have cull faces; per such direction the mesher reads the neighbour id, tests
  `full_faces[neighbor] >> opposite` (a table read), then the leaf and ice rules, then
  `FaceVisibility::should_render_face(state, neighbor, d)` (`horizon-world/src/block_render.rs:200`), a
  state-pair function with a per-worker shape-pair cache. The result is one `visible_mask` byte per
  cell, and faces whose `cull` is outside it are skipped (~2797).
- Tints: `Tints` (`mesher.rs:2083`) resolves each face's tint index through the state's `Info::tints`
  (vanilla sources, colormaps) or a mod's `BlockTintSource` (`mesher/mod_tint.rs`), cached per (block,
  tint index) per section. Mod tint callbacks and `add_section_geometry` renderers already run on workers
  with a read-only `BlockAndTintGetter` (`Region` in `mod_tint.rs`, ~268), whose documentation says block
  entities are not part of the region. They are native-only (`SectionGeometry` and `BlockTintSource` are
  not Wire types).
- Block entities: the worker only records `out.block_entities.push((pos, id))` (`mesher.rs:2645`). The
  entity lives in `world.block_entities` (`ModBlockEntity`, `chunk/block_entity/mod_models.rs`, with a
  `ModRevision`), is drawn per frame by `block_entity_render` and the mod's `block_entity_submit`
  (`game/modding/native_block_entity_draw.rs`), and never reaches the chunk mesh.
- Remesh: `World::set_block` marks the section, the vertical neighbours on a section face, the
  horizontal neighbours on a chunk border and the diagonal (`world.rs` ~600-665) in `dirty_sections`.
  Light changes mark through `light_updated` (`streaming.rs:1688`). Nothing marks a section because a
  block entity's fields changed.
- Light: sampled from `pad.light` (a nibble pair per cell) in `mesher/lighting.rs`; mod emitters appear
  as `out.lights`. Horizon Extras' dynamic light (`dynamic_light.rs`) is a render-time GPU overlay of at
  most `MAX` sources and never touches meshes or the light engine.

### Why the answers do not fit

1. **Model data.** The mesher is a pure function of (state id, position, neighbour ids, light). There is
   no per-position payload, workers cannot see `world.block_entities`, and nothing dirties a section when
   an entity changes. `block_entity_submit` draws per frame and cannot feed the chunk mesh or a loader's
   baked model (`mod_model_loaders.rs` bakes once per model, with no position).
2. **hidesNeighborFace.** Culling is state-pair tables (`full_faces`, `should_render_face`) or the
   whole-state `hidden_states`. The question carries `level` and `pos`, so it is per cell pair and cannot
   become a table without losing meaning. Asked naively for every face it is about 24,000 calls per
   section.
3. **Aux light.** The light engine's emitters are blockstate emission (`Info::emission`). There is no
   second emitter source, and `Chunk` has no unsaved side store the engine reads.
4. **Dynamic tints.** Tints are baked into vertex colours at mesh time; a change means a remesh. No
   per-position value array exists for the shader or mesher to reread.
5. **getModelDataManager and the getter's getModelData.** The worker's `Region` getter has no such read,
   and a manager needs the block-entity store the worker lacks.

## 3. Design

Principle (the one `PartTables` and `hidden_states` follow): the client thread resolves mod answers into
plain data before a job starts, and workers read plain data. The existing exception, worker-run tint and
section-geometry callbacks, is extended only where the query truly depends on position and neighbours
(face hiding and selection).

### 3.1 Per-position model data

**Data.** A block entity part (a new client-side `BlockEntityPart` hook, `block_model_data`) returns
`ModelData`: up to 16 `(property id, value)` entries. A property is registered once at load
(`register_model_properties`, ids like `mymod:connections`) with a declared type: `Bool`, `Int(i32)`,
`Float` (finite), `Enum(n)`, `Bits(u32)`, `Str` (at most 64 bytes) or `Ref(identifier)` (a registry id such
as a facade block, resolved to a state id at registration). No arbitrary objects; porters map NeoForge's
typed properties onto these. Limits: 16 properties, 256 bytes encoded per position, 64 KiB per section.
Over a limit the position's data is dropped and logged once.

**Where it lives.** Not on the worker's `Arc<Chunk>`. A client `ModelDataStore` beside
`world.block_entities` holds, per section, an `Arc<ModelDataSection>`: sorted
`(cell index u16, values)`. It is immutable per version: an update builds a new `Arc`, so a worker
holding the old one is unaffected. A section with no data has no entry, so the empty cost is one `None`.

**Invalidation (`requestModelDataUpdate`).** `request_model_data_update(pos)` is a Host call on the client
thread. It marks the entity "model data dirty". At the end of the client tick (batched, so many requests
in a tick cost one pass) the game calls `block_model_data` for each dirty entity and canonicalises the
result. Only if it differs from the stored value does it install a new `ModelDataSection` and mark
sections dirty, with the same border rule as `set_block` (a border position dirties the adjacent
sections, because the model of a neighbour may read it; a property declared `neighbour_visible = false`
skips that). Equal data means no remesh. Also dirtied automatically: entity creation and removal (the
store entry goes with the entity), the first data packet after chunk load, block replacement, and
resource reload (everything recomputed, since property types may change). `block_model_data` runs on the
client thread only; a panic or trap disables that part for the generation, as other hooks do, and the
position meshes with empty data.

**Reaching the worker.** The job captures a `ModelDataRegion` (3x3 `Option<Arc<ModelDataColumn>>`) with
the chunk `Arc`s at dispatch. It costs nine `Option` clones and only when the store is non-empty
(`has_model_data()`); otherwise all are `None` and the mesher never reads it. Worker reads are
lock-free.

**Cache keys.** A per-state bit `Info::wants_model_data` (set at load from the part table, mirroring
`Info::block_entity`) gates everything. For such a cell the mesher computes `ModelKey { state,
data_hash }` and memoises the selected slots in a worker-local
`FxHashMap<(state, data_hash, resource generation), Arc<[u32]>>`, so 10,000 identical pipes cost one
evaluation. The remesh trigger is the section's dirty flag, never per-frame polling. Stale results are
dropped by the existing mesh sequence number (`Done::Meshed(.., seq)`).

**Consuming it in a model loader.** Today `ModLoaders::quads(loader, model, config)` bakes once, with no
position. Add `register_data_models`: for a model id the mod supplies a selector from `ModelDataView` to
slots of models it baked at load (standalone ids), the same bake-once shape as multipart choices
(`CompiledChoices`). Per-position quad generation stays out; porters who need it use
`add_section_geometry`, which can read `level.model_data(pos)`. Two forms: a declarative table (property,
value to standalone model id, or a bitmask of connection sides) evaluated by the mesher's own code (works
for native and wasm), and a native `Send + Sync` pure function. The call site is the existing
`model_slots_at_small` site (~2698): when `state.wants_model_data` and the cell has data, call the
selector, else the normal lookup. `CullFlags` are unioned over the returned slots as today.

**API reads.** `BlockAndTintGetter::model_data(pos) -> Option<ModelDataView>` (reads the captured region;
outside it, `None`). A client `Host` read `level_model_data(pos)` covers `getModelDataManager` for
non-worker code. Tint sources, face hiding and section geometry get it through the getter they already
receive. `getModelDataManager().requestRefresh(pos)` maps to `request_model_data_update`; for a position
with no block entity it is a no-op in v1 (see open questions).

### 3.2 Per-face neighbour hiding

- `supports_external_face_hiding(state)` is resolved into a per-state bit `Info::asks_neighbours`, built at
  join and on `refresh_render_visibility`, like `hidden_states`. With no mod, no bit is set.
- `hides_neighbor_face(level, pos, state, neighbor_state, dir)` runs on the worker only when the block
  that would do the hiding has the bit. Insert it where the mesher already has the neighbour id
  (`mesher.rs` ~2719), after the `full_faces` test and the leaf and ice rules and before
  `should_render_face`: `if info[neighbor].asks_neighbours && hides(..) { continue }`. It can only hide
  more, as in NeoForge, so it composes with every existing rule and the `visible_mask` byte.
- Cost: a cell pays only for a direction that has a cull face, a non-air neighbour and a neighbour with
  the bit. With no such block, one extra byte test per tested neighbour. With them: at most 6 asks per
  cell, memoised per worker as `(state, neighbor_state, dir) -> bool` when the registration declares
  `pure_by_state` (the common case, such as connected glass); position-dependent answers (reading model
  data or neighbours) are asked each time. Budget: 20,000 asks per section; beyond it the mesher stops
  asking and logs once, so faces show.
- Occlusion: hiding a face removes geometry only. `full_faces`, `solid` and section connectivity are
  unchanged, so visibility stays conservative (more visible, never less), unlike the wholesale hiding
  of [mesh-visibility.md](mesh-visibility.md).
- Wasm: impure answers are native-only in v1. A wasm mod supplies `pure_by_state` answers as a sparse
  table (rows only for states with the bit, six bits per neighbour state), resolved on the client thread
  like `PartTables`. Built as `register_face_hiding` rules (slice 6); the native `FaceHider` is refused for wasm.

### 3.3 Aux light

- Store: per chunk on the client, `FxHashMap<packed local pos, u8>` (0 to 15), not saved, rebuilt from the
  part method `aux_light_emission(pos)` when the entity loads, on `request_model_data_update` and on
  resource reload. Client rendering only in this design.
- Feeding the light: the client light engine's emitters come from `Info::emission` by block id
  (`light.rs`). Use `max(info.emission, aux.get(pos))` at the same scan. A change re-queues the same
  light update a blockstate emission change does (`light_edits` and `dirty_light` in `world.rs`), so
  neighbouring sections remesh through the light path. Empty sets cost one `is_empty()` per section scan.
- The mesher needs nothing: it already reads `pad.light`. Whether aux positions join `out.lights` (the HDR
  emission tier) is an open question.
- This is not `dynamic_light.rs`, which stays outside the light engine on purpose.

### 3.4 Dynamic tints

1. **Per-position tint at mesh time (v1).** `collect_dynamic_tint_values(state, level, pos, out)` is
   resolved as `BlockTintSource::color_in_world` is (`ModLayer::Source`, `mod_tint.rs`), with
   `level.model_data(pos)` available so a cable can colour from its entity. It already runs on workers,
   once per (block, tint index) per section. A change remeshes the section through
   `request_model_data_update`. This covers most uses.
   For wasm (and any part), the client-thread route of slice 10 gives the same values: the part pushes
   them per position at the tick-end pass and the mesher applies them as it applies the callback's.
2. **Value changes without remesh (v2, optional).** The vertex's tint index would address a per-section
   `u32` storage buffer, so a colour change uploads only that array. It needs a vertex format and shader
   change and coexistence with shader packs (`QuadLook`, [hdr-passes](../../hdr-passes.md)), so it waits
   for a measured need.

### 3.5 Performance budget

- **No mod uses any of it:** `has_model_data()`, `asks_neighbours` and aux light are all false. Extra work
  per section: nine `Option` checks at dispatch, one `bool` test per cell that already has a block entity,
  one byte test per face-neighbour test, one `is_empty()` per light scan. No allocation, no hash, no mod
  call. Gate: the section mesh benchmarks and `reuse_tests` must show no change beyond noise.
- **Model data in use:** per section holding data, one index or search per cell with `wants_model_data`,
  a memo lookup, and the selector on a miss. At most 64 KiB per section, shared through `Arc`.
- **Face hiding in use:** at most 6 asks per candidate cell, 20,000 per section, memoised when pure.
- **Client thread:** `block_model_data` calls are batched at tick end, one per changed entity; steady
  state zero.

### 3.6 Threading

| Thing | Runs on |
| --- | --- |
| `block_model_data`, `aux_light_emission`, `request_model_data_update` | client (world-owning) thread |
| `ModelDataStore` and aux light writes | client thread |
| Native selector, impure `hides_neighbor_face`, dynamic tint | meshing worker, read-only, `Send + Sync`, panic-guarded (a failed callback is disabled as `mod_geometry::Renderer::failed` is) |
| Model data reads | worker, from captured `Arc` snapshots, no locks |

A job holds `Arc` snapshots, so a later store write cannot change a running job's input; the write marks
the section dirty so a newer job follows, and the sequence number discards the old result. Teardown
follows section-meshing.md: stop scheduling, drain jobs, then unload native code.

### 3.7 Wasm boundary

Worker-run callbacks stay native-only in v1, as `BlockTintSource` and `SectionGeometry` are today. What
crosses to wasm:

- `block_model_data`, `aux_light_emission`, `request_model_data_update` and property registration are
  client-thread part and host methods, so they get generated adapters on both targets. `ModelData` is a
  Wire value over the typed property list (bounded lengths, no objects). Generated coverage rows are
  needed for both targets.
- Selection without a worker callback: the declarative table (3.1), which native mods can use too.
- Pure-by-state face hiding as a sparse table (3.2).
- Impure face hiding and arbitrary worker tint on wasm are refused at registration, naming the
  capability, as baked-models.md refuses unsupported registrations.
- Positional answers a wasm mod can give without a worker: fluid overlay, fluid face hiding and dynamic
  tint values (slice 10), asked on the client thread and stored per position.

## 4. Implementation plan (ordered, independently testable slices)

1. **Property registry and `ModelData` value (vocab only).** *Done* (`horizon-mod-vocab/src/model_data.rs`). Deviation: a mod addresses a property by its string id in `ModelEntry`, so the value is a Wire type for the hooks of slice 2; the registry hands out a `ModelPropertyId` handle and `ModelData` stores sorted `(handle, value)` pairs. A `Ref` value carries the declared identifier (checked against the property) and the registry keeps the state id it resolved to. `register_model_properties`, `ModelData`,
   limits and validation in `horizon-mod-vocab`. Test: every type, limit rejection (17 properties, 257
   bytes, NaN), duplicate id refusal.
2. **`ModelDataStore` and section dirtying.** *Done* (`horizon-client-render/src/model_data.rs`, `game/modding/native_model_data.rs`). As built: hooks `register_model_properties` (client, once at start; the registry is process-global, first install wins) and `block_model_data` (block-entity scope, collects `ModelEntry` by property id); host call `request_model_data_update(pos)`; the store lives in `World::model_data` and keeps per section a sorted `(cell, ModelData)` list in an `Arc`; the tick-end pass runs after the client block entity ticks (`tick_block_entity_anims`). A first answer is requested when an update tag is merged into a mod block entity (chunk data and update packets both go through `remote_block_entity_data`). Deviations: (a) `Ref` properties are resolved by `ModelPropertyRegistry::resolve_refs` once the block registry exists, not at registration (nothing reads the state id before slice 4); (b) a block replacement does not drop the entry directly, since the game removes the block entity after the write: the write queues a re-ask for a position holding data and the tick-end pass finds the entity gone (a surviving entity answers again, equal data changes nothing); chunk unload drops the column; (c) resource reload does not recompute yet (property types cannot change after start in this build); (d) the per-section 64 KiB limit refuses a position's data, logged once, and the position is cleared. Test: `game::model_data_tests` (daily, needs the prepared resources) covers batching, equal data, border neighbours, and removal. Copy-on-write store, `block_model_data` hook,
   `request_model_data_update` Host call, tick-end batching, dirty-on-change with the `set_block` border
   rule. Game test with a part: a changed request dirties exactly the section (plus neighbours on a
   border); unchanged data dirties none; entity removal drops the entry and dirties.
3. **Worker snapshot.** *Done* (mesher, `streaming`, `mesher/model_data_tests.rs`). As built: `Job::Mesh` carries a `ModelDataRegion` captured from `World::model_data` when the job is queued (and for the immediate nearby meshing); the worker hands it to the mesher through `MeshScratch::set_model_data`, and the tint getter's `BlockAndTintGetter::model_data(pos)` reads it, so `colorInWorld`, `add_section_geometry` and later face hiding see it. Deviations: (a) the store is per section, so the region is the 3x3x3 sections around the job's (27 `Option<Arc>`, all `None` and nothing counted while the store is empty, `model_data::CAPTURES` counts the non-empty captures), not 3x3 columns; (b) the getter returns `Vec<ModelEntry>` by property id (empty for none), not a `ModelDataView`, because `ModelData` itself is not a Wire type; (c) the client Host read is `level_model_data(pos)`, same shape; (d) `Info::wants_model_data` is not added here: nothing selects models by data until slice 4, which needs the gate. Viewed levels (other dimensions) capture nothing. Test: the mesh job reads the captured data and not a later write, and no capture reads none. The zero-capture counter is checked in the store test. Rows in `neoforge-extensions.md` stay Missing: a model that consumes the data (`BlockStateModel.collectParts`) needs slices 4 and 5; until then only a tint source or section geometry reads it. `ModelDataRegion`, `BlockAndTintGetter::model_data`, `level_model_data`,
   `Info::wants_model_data`. Test, in the style of `mod_tint_tests.rs`: a worker-run tint source reads
   the data; with an empty store, zero captures (counter).
4. **Data-driven model selection.** *Done* (`models/catalog/data_models.rs`, `mesher/data_models_tests.rs`). As built: hook `register_data_models` (client, once at start, collect) pushes `DataModel { block, parts: [DataPart { model, when }] }`, where `model` is a standalone model id and `when` one of `Always`, `BitSet { property, bit }`, `Equals { property, value }` over a registered property; wasm gets it too, since the mesher evaluates it. Every resource load binds the registrations to that load's standalone slots (`StateModels::apply_data_models`, called by `prepare_with_models`), so a reload regenerates them. The call site is the `model_slots_at_small` one: a position with model data whose block has a selector draws the selected slots (none matching draws nothing); any other position takes the normal lookup, and `CullFlags` are unioned over the slots as before. Deviations: (a) `Info::wants_model_data` is not a per-state bit; the gate is `catalog.has_data_selectors()` and a non-empty captured region, tested once per section, then one `Vec` index per model cell (a level with no model data pays one bool per section, a section with none the same); (b) the memo is per mesh (`MeshScratch::data_memo`, cleared at each section), keyed by (state id, 64-bit hash of the data), not per worker across generations, which makes a stale answer after a reload impossible; (c) a part naming an unknown property, unloaded standalone model or bit past 31 is logged and left out. Tests: a Bits property switches the drawn part, 64 equal positions are one evaluation, a new capture changes the answer, no capture draws the blockstate model, a second `apply_data_models` (a reload) changes it; and the game test `game::model_data_tests` checks a block entity's update selects the parts of its new data. 
5. **Native selector callback.** *Done* (same files). As built: hook `register_model_selectors` (client, once at start, native only: its doc line says "Not on wasm", so a wasm mod's registration is refused at generation) hands out a `ModelSelectors` registry; `register(blocks, Arc<dyn ModelSelector>)`, where `select(block, data: &[ModelEntry]) -> Vec<String>` returns standalone model ids and is pure in its inputs (the memo of slice 4 relies on it). It runs on the mesh worker inside `catch_unwind`: a panic disables that selector for the process, the blocks it serves draw their blockstate models, and it is not asked again. A native selector for a block replaces a declarative table for it. Deviation: the selector gets the block id and the entries, not the state or a level getter, because a pure function of (state, data) is what the memo can key; a selector that needs more (neighbours) uses `add_section_geometry`. Test: a selector picks per data and is asked once per distinct data; a panicking one falls back and is asked once in total.
6. **Face hiding.** *Done* (`mesher/face_hiding.rs`, `mesher/face_hiding_tests.rs`). As built: two registrations, both client, once at start: `register_face_hiding` (declarative `FaceHidingRule { block, hides, sides, accepts_external }`, native and wasm, becomes a sparse per-state table: a bitset of hidden neighbour states and a side mask per hider) and `register_face_hiders` (native only, a `FaceHider` with `hides_neighbor_face(level, pos, state, neighbor_state, direction)`, `supports_external_face_hiding(state)` resolved per state when the tables build, and `pure_by_state`). The table lives beside the tint layers (`MeshTables::mod_tints.face_hiding`), bound when the tables build; the mesher tests `is_empty()` once per section and, per candidate face, asks after the leaf and ice rules and before `should_render_face`: the face's block must accept external hiding and the neighbour must have a hider. Deviations: (a) `Info::asks_neighbours` is the `hiders` vector's `Some` rather than an `Info` bit, so no `Info` changed; (b) native pure hiders are memoised per section, not per worker; (c) a native hider needs the game-prepared block states (as section geometry does), so `mod_tint_values` is built when one is registered; (d) a native hider for a block replaces its rule's hiding (the rule's `accepts_external` stays); (e) the asked side is the neighbour that hides (NeoForge's choice is unverified); (f) `shouldHideAdjacentFluidFace` and `shouldDisplayFluidOverlay` stay on their own tables (their positional forms are slice 10). Tests: a hiding neighbour removes exactly the seam face, the side mask and the opt-out keep it, a pure hider is asked per distinct pair, the budget leaves faces showing, a panicking hider is disabled, and a hider for a block not in the section is never asked. Original plan: tests: a hiding
   neighbour removes exactly the seam faces; `full_faces` and connectivity unchanged
   (`visibility_tests.rs`); budget exhaustion leaves faces visible; benchmark unchanged with no such
   state.
7. **Aux light.** *Done as a light-engine emitter* (`Chunk::aux_emission`, `light.rs`; the mesher-side flood it started as is gone) As built: part hook `block_aux_light` (block entity, replace, `Option<u8>` level) asked at the tick-end pass beside `block_model_data` (so `request_model_data_update` and the update tag trigger it, and the pass runs for a mod that has aux light but no model property); levels live in the same `ModelDataSection` (a sorted `(cell, level)` list, copy-on-write, so a job's captured snapshot is immutable); a change marks the 26 sections around dirty. The mesher folds the captured sources into the padded block light after the padded fill, only when the job captured some: a flood through non-solid cells, one level a block, over the section and its two-block rim, a source outside the rim entering it by distance alone. Deviation from the plan below: it is not a light-engine emitter (`light.rs`, `light_edits`), so the engine, mob spawning, `brightness` reads and the server never see it, and light does not cross a section seam by occlusion the way engine light does; the engine route (`Chunk::dynamic_emission`'s seeding) is the upgrade. Tests: level 12 falls off by one a block, a wall stops it, a source in the next chunk reaches the rim, removal restores the light, and the mesher's vertex light shows it. Original plan: Store, `aux_light_emission`, emitter scan, light re-queue. Tests: aux level 12 lights
   neighbours like a block of emission 12; removal darkens; nothing is saved.
8. **Dynamic tint list.** *Done* (`mesher/mod_tint.rs`, `mesher/dynamic_tint_tests.rs`). As built: `BlockTintSource::collect_dynamic_tint_values(state, metadata, level, pos, values)` with the gate `uses_dynamic_tint_values` (default false, so a source that does not use it is never called); the mesher's per-(block, tint index) ask fills the list and a face with tint index `i` takes `values[i]` when there is one, `color_in_world` otherwise; the level can read `model_data(pos)`. Native only, like the source itself. Tests: a leaf's face takes the value from its model data, a new capture changes it, a source that opts out is never asked. Original plan: `collect_dynamic_tint_values` over `ModLayer::Source` with model data. Test: a
   data change changes the face colour after the remesh.
9. **Wasm adapters.** *Done* (`horizon-mod-wasm/tests/fixture/src/model_data.rs`, `game/modding/model_data_wasm_tests.rs`). As built: the adapters are generated from the declarations, so the work was the checks and the refusals. A compiled guest implements `register_model_properties`, `register_data_models` and `register_face_hiding` on its `Hooks`, answers `block_model_data` and `block_aux_light` as a `BlockEntityPart`, and calls `request_model_data_update` and `level_model_data` on the client host; the declarative table and the sparse face table are the same ones native mods use, evaluated by the mesher. Refused for wasm, by a `Not on wasm: <why>.` line the generator turns into a gated-out method and the reference shows: `register_model_selectors`, `register_face_hiders`, and `BlockTintSource::uses_dynamic_tint_values` / `collect_dynamic_tint_values` (a worker callback per block and tint index on every mesh would queue behind the mod group's one lock). The generator's coverage check fails the build if one of these loses its reason. Deviation: the design's "arbitrary worker tint on wasm" stays as it was before this work (`BlockTintSource`'s other methods already cross for wasm); only the new dynamic list is refused. Test: the fixture's pipe block, run in the game, shows a guest's data, aux light and models reaching the store and the catalog's selection, the face rule installed, and the client host calls crossing (needs `HORIZON_WASM_FIXTURE` and `HORIZON_WASM_STD`).
10. **Positional fluid answers and client-thread tint values.** *Done* (`model_data.rs`, `mesher/fluid.rs`,
    `mesher/mod_tint.rs`, `game/modding/native_model_data.rs`, `game/modding/positional_render_tests.rs`). The
    same pattern as slices 2 and 3, for three more questions that depend on a position and that a wasm mod
    could not answer on a worker: part hooks `should_display_fluid_overlay_at`,
    `should_hide_adjacent_fluid_face_at` and `block_dynamic_tint_values` (block scope, native and wasm, client
    thread). As built: (a) the tick-end pass (`flush_model_data_requests`) asks them for each requested
    position beside the model data hooks; a position is also requested when a block whose part answers one is
    written (`World::positional`, the states that listen, resolved with the render visibility tables at join and
    on `refresh_render_visibility`) and when a chunk holding such a state loads (`install_chunk_block_entities`,
    through the palette-skipping `blocks_where`), so a mod need not call `request_model_data_update`; (b) the
    fluid hooks are asked for every fluid the per-state tables are built for, the overlay and the six
    directions' hidden bits each starting from the per-state answer, and stored in the position's section as a
    sorted `(cell, fluid id) -> FluidAnswer { overlay, hidden }` list; the tint list is a sorted `(cell, Arc<[u32]>)`
    list in the same copy-on-write `ModelDataSection`, so a job's captured snapshot is immutable and an empty
    store holds no entry; (c) a changed fluid answer marks the sections like a block write (neighbours across a
    border, since the face belongs to the fluid beside the block), a changed tint list its own section only;
    equal answers dirty none; (d) the mesh job's 3x3x3 `ModelDataRegion` carries a flag per kind (set at
    capture), the fluid mesher gets the region only when it has fluid answers (one clone per section) and reads
    the neighbour cell's answer for its fluid, which replaces the table's bit and overlay choice there, and the
    tint `ask` reads the list before it asks the source's native worker callback (which stays, gated by
    `uses_dynamic_tint_values`); the list needs the block to have a tint source, since a face only asks one for
    its tint index. With no part answering, `World::positional` is empty, the pass asks nothing, regions carry
    no flag and the mesher tests one `Option` per fluid cell and one flag per tinted ask. Tests:
    `mesher::part_tables_tests` (the position's overlay and hidden face reach the fluid quads, replacing the
    table; copy-on-write and zero capture), `mesher::dynamic_tint_tests` (a client list colours the leaf like the
    callback and wins over it), and the daily `game::positional_render_tests` (write-queued asks, equal answers
    dirty none, a changed tint remeshes, replacement drops the answers).
11. **Optional: buffer-backed dynamic tints**, only with a measured case.

Each slice that closes a row updates `neoforge-extensions.md` and recounts it
(`python tools/neoforge_extension_counts.py`).

## 5. Open questions

- NeoForge allows model data for positions without a block entity (the manager is level-wide). Recommend
  no in v1: a facade is a block entity in practice, and plain blocks have no attachment holder yet
  ([part-instance-state.md](part-instance-state.md)).
- Exact NeoForge 26.3 refresh timing and aux light semantics (block light only? server side?) are
  unverified; confirm from public javadoc before slices 2 and 7 are final.
- Should neighbour dirtying be the default? Recommend only for properties marked `neighbour_visible`, to
  limit remesh fan-out.
- Does an aux emitter need the HDR emission tier (`out.lights`, `hdr_tier`) or only light levels?
- Can wasm get impure worker callbacks later (isolated worker instances, as section-meshing.md sketches)?
  Out of scope until that capability exists.
- Server-side aux light (spawn checks) is not designed here.
