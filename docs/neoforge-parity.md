# NeoForge parity: what Horizon has

Where Horizon stands against NeoForge 26.3's whole public API, for porting any full NeoForge mod. The live checklist of work in progress is the GitHub issue [NeoForge parity tracker](https://github.com/KubePixel/kuberizon/issues/2);
this page is the full picture and is updated when work lands.

✅ has a Horizon route that works · 🟡 partial · ❌ missing

Last updated: 2026-12-08.

## Core loader

| NeoForge system | Horizon equivalent | Status |
| --- | --- | --- |
| Mod loading (FML, `neoforge.mods.toml`, dependencies) | `horizon-mod.toml` manifest, dependency order | ✅ |
| Load phases (construct, common setup, load complete, IMC) | `Hooks::register`, first server reload, direct calls between mods ([load phases](modding/src/concepts/load-phases.md)) | ✅ |
| Event bus: all 389 NeoForge events | One hook per event, or a route through data, the API or load phases ([every event](neoforge-events-coverage.md), [routes](modding/src/reference/neoforge-events.md)) | ✅ 389 answered, 0 partial, 0 missing |
| Built-in registries (`DeferredRegister`: blocks, items, entities, BEs, menus, sounds, particles, effects…) | `Registrar` methods and content files | ✅ |
| Custom registries (`NewRegistryEvent`) | `declare_mod_registry`, `ModRegistry<T>`, tags | ✅ native and wasm |
| Datapack registries | `declare_datapack_registry` | ✅ |
| Config (`ModConfigSpec`, sync to client) | Mod config files, `mod_configs` hook, settings | ✅ |
| Load conditions (`ICondition`) | `load_conditions` | ✅ |
| Networking (`RegisterPayloadHandlersEvent`) | `payload_handlers` | ✅ |
| Configuration tasks | `register_configuration_task` | ✅ native and wasm |
| Permissions (`PermissionAPI`) | Nodes of 4 kinds, selectable handlers, command paths, contexts, resolvers ([design](design/mod-api/permission-nodes.md)) | ✅ native and wasm |
| Commands (`RegisterCommandsEvent`, client commands, argument types) | `register_commands`, `register_client_commands`, `command_arguments` | ✅ |
| Game tests | `register_game_tests` | ✅ |
| Fake players | Fake action support in the server | ✅ |

## Gameplay data and content

| NeoForge system | Horizon equivalent | Status |
| --- | --- | --- |
| Capabilities (item / fluid / energy on blocks, entities, items) | Capability keys (`ITEMS`, `FLUIDS`, `ENERGY`…) | ✅ |
| Data attachments | Attachments (with codecs and syncing) | ✅ |
| Data maps | Data maps | ✅ |
| Tags | Tags (including mod registries) | ✅ |
| Recipes (custom types, serializers, ingredients) | `crafting_recipes`, `recipe_serializers` | ✅ |
| Recipe book categories | `recipe_book_categories` | ✅ |
| Global loot modifiers | `Registrar::loot_modifier_type` plus `data/neoforge/loot_modifiers/global_loot_modifiers.json` and `data/<ns>/loot_modifiers/*.json`; also `loot_drops`, `loot_table_load`, loot functions and conditions | ✅ every table roll: block, mob and use drops (`loot_drops` step), container first rolls, fishing, brushing, `/loot`, vault rewards, trial spawner rewards and ominous items, armor stands, gift tables (eggs, scutes), spawner equipment tables and a mod's own `roll_loot_table`; conditions see the table, block, tool, explosion, `this`, `attacker` (the killing player or mob), the origin place and `killed_by_player`. `location_check` with an offset does not hold (the place has the origin's facts only) |
| Biome modifiers | `biome_modifiers` | ✅ |
| Structure modifiers | `data/<ns>/neoforge/structure_modifier/*.json` (add and remove spawns, clear overrides, conditions, mod order) | ✅ |
| Worldgen (dimensions, chunk generators, biome sources, density functions, structure types) | Parts for each | ✅ |
| Entity attributes and spawn placements | `declare_entity_attributes`, `declare_spawn_placement` | ✅ |
| Forced chunks (ticket controllers) | `register_ticket_controller` | ✅ |
| Item abilities | Item abilities | ✅ |
| Villager trades, brewing, fuel | Data (26.3 made them data) plus trade and brewing hooks | ✅ |
| Custom stats, game rules, creative tabs, sound events | All registrable | ✅ |
| Fluid types (`FluidType`) | World fluids (fluid file: flow, bucket and its sounds, fog, explosion resistance, `FluidType` properties) | ✅ |
| Chunk data load/save (`ChunkDataEvent`) | `chunk_data_load`, `chunk_data_save` (namespaced keys), or chunk attachments with codecs | ✅ |

## Extension methods

NeoForge 26.3 has 62 extension interfaces with 444 methods as the page counts them (`python tools/neoforge_api_list.py`
lists them). Every method has a verdict in
[neoforge-extensions.md](design/mod-api/neoforge-extensions.md); recount with
`python tools/neoforge_extension_counts.py`, which prints one row per interface. n/a means the method has no meaning for
a Horizon mod (data generation helpers, Java-only plumbing, vertex consumers).

The 8 gameplay interfaces (9 rows in the page: the menu and dispensible container interfaces are two):

| Interface | Methods | Covered | Partial | Missing | n/a |
| --- | ---: | ---: | ---: | ---: | ---: |
| Block | 60 | 59 | 0 | 0 | 1 |
| Block state | 57 | 56 | 0 | 0 | 1 |
| Item | 47 | 47 | 0 | 0 | 0 |
| Entity | 33 | 32 | 0 | 0 | 1 |
| Living entity | 6 | 6 | 0 | 0 | 0 |
| Block entity | 9 | 9 | 0 | 0 | 0 |
| Fluid | 9 | 9 | 0 | 0 | 0 |
| Menu and dispensible container | 2 | 2 | 0 | 0 | 0 |
| **Subtotal** | **223** | **220** | **0** | **0** | **3** |

The other 53 interfaces (including the new fluid-state one), grouped by area:

| Area | Methods | Covered | Partial | Missing | n/a |
| --- | ---: | ---: | ---: | ---: | ---: |
| Client: items, blocks, fluids, mob effects | 28 | 28 | 0 | 0 | 0 |
| Client: key mappings, font, locale, session | 14 | 14 | 0 | 0 | 0 |
| Client: rendering (render state, vertex consumer, block entity renderer) | 8 | 5 | 0 | 0 | 3 |
| Packet listeners, packet flow, player list, chunk cache | 17 | 14 | 0 | 0 | 3 |
| Byte buffer, holders, registries | 27 | 22 | 0 | 0 | 5 |
| Item stack and item properties | 38 | 37 | 0 | 0 | 1 |
| Level, block getter, player, server | 29 | 26 | 0 | 0 | 3 |
| Fluid state, bucket pickup, boat, rail, fallable, mob effect, attribute, command source | 28 | 27 | 0 | 0 | 1 |
| Data generation (tags, recipes, advancements, models), transformation | 32 | 0 | 0 | 0 | 32 |
| **Subtotal** | **221** | **173** | **0** | **0** | **48** |

| All 62 interfaces | Methods | Covered | Partial | Missing | n/a |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Total** | **444** | **393** | **0** | **0** | **51** |

## Client

| NeoForge system | Horizon equivalent | Status |
| --- | --- | --- |
| GUI layers | `register_gui_layers`, layer pre/draw/post hooks | ✅ |
| Key mappings | `register_key_mapping` | ✅ |
| Entity renderers and layers | `register_entity_renderers`, entity layers | ✅ |
| Block entity renderers | Block entity drawing parts | ✅ |
| Models (loaders, standalone, baking result) | `register_model_loaders`, `standalone_models`, `modify_baking_result`, `model_baking_completed` | ✅ |
| `ModelData` (dynamic block models) | `block_model_data`, `block_state_model_data`, typed model properties, `register_data_models`, `register_model_selectors` | ✅ |
| Render pipelines and shaders | `register_render_pipelines`, shader params | ✅ |
| Particles (providers, groups) | `register_particle_providers`, particle groups | ✅ |
| Item decorations and tooltips | `item_decorations`, tooltip hooks | ✅ |
| Client extensions: effects (visibility, HUD and inventory icons) | Effect files and effect hooks | ✅ |
| Client extensions: blocks (hit and break particles, sounds, tints) | Block part hooks, `block_dynamic_tint_values` | ✅ |
| Client extensions: items (arm pose, bob, spread, scope, first-person overlay, hand transform, font) | Item part hooks and existing routes | ✅ |
| Client extensions: armour (layer tint, texture, dye, custom 3D model) | `armor_layer_tint`, `armor_layer_texture`, `armor_model_submit` | ✅ |
| Client extensions: fluids (textures, tint, fog) | Fluid file and fluid models | ✅ |
| Map decoration renderers | `map_decorations` (sprites), `map_decoration_draw` (own drawing) | ✅ |
| Hidden neighbour faces (`hidesNeighborFace`) | `register_face_hiders` (native), `register_face_hiding` (declarative, native and wasm) | ✅ |

## Beyond NeoForge (needed by Create)

| System | Status |
| --- | --- |
| Moving structures (contraptions) | ✅ core done, explosions break carried blocks, carried block entities drawn and synced |

## Mixins real mods use

NeoForge's API is not the whole story: real mods also patch Minecraft with Mixin and access transformers.
[`mod-api/mixin-targets.tsv`](mod-api/mixin-targets.tsv) maps the 200 Minecraft members that the most mods
patch (census of 324 NeoForge 1.21.1 mod jars: 197 use Mixin, 143 use access transformers, 1303 distinct
vanilla members) to their Horizon counterpart, each with the file and line it was found at:

| Status | Rows | Meaning |
| --- | ---: | --- |
| hook | 74 | a mod-API hook answers the same purpose |
| host | 58 | a host or registrar method gives the same data or action (most accessors and transformers) |
| native | 10 | no API counterpart; a `[[native.mixin]]` row targets the Horizon function that does the job |
| n/a | 52 | Horizon does not need it (data generation, Java GUI or model internals Horizon replaces) |
| gap | 6 | nothing yet |

194 of 200 have a counterpart. The gaps: a structure-start veto or replace (`ChunkGenerator#tryGenerateStructure`,
8 mods), code-defined structure processor types (`StructureProcessor#getType`, 6), template placement
(`StructureTemplate#placeInWorld`, 6), jigsaw pool element reads (`SinglePoolElement#template`, 5), the container
drag stack (`AbstractContainerScreen#draggingItem`, 8) and the visible section list (`LevelRenderer#visibleSections`, 4).
Beyond the 200, 698 more census targets have rows (rank `census2`, every target 3 or more mods patch included):
192 hook, 238 host, 5 native, 241 n/a, 22 gap. A 1.21.11 Fabric pack adds 322 rows (rank `census-fabric`, every vanilla target 2 or more of its mods patch): 120 hook, 39 host, 2 native, 138 n/a, 23 gap; they keep the 1.21.11 names, which may be newer than 1.21.1. Mod ports add rows beyond the 200 (rank `port:<modid>`) and end the note of a row they checked with "Checked by port:<modid>.".
Several `hook` and `host` rows cover only part of what the mods do; their notes say so. The native target paths are
found in the source but not yet built as mixins. Tracking: [KubePixel/kuberizon#4](https://github.com/KubePixel/kuberizon/issues/4).

Beyond the 200, [`mod-api/mixin-candidates.tsv`](mod-api/mixin-candidates.tsv) lists 7,836 vanilla members that
Horizon's own doc comments name as the method a function ports (`` /// `DropperBlock.dispenseFrom`: ``), each
with the Horizon items that name it; only pairs whose class and member exist in the 26.3 jars are kept, and test
files are left out. A row is a candidate route, not a checked one: a mod port confirms it with REA
(`tools/rea_vanilla.py`) and then adds the member to `mixin-targets.tsv`. Against the same 324-jar census,
the table and the candidates together give a starting point for 23% of the member records mods patch (the
table alone: 9%). Regenerate with `python tools/mixin_doc_index.py` (needs `python tools/lab.py prepare`).

## Real gaps

None in NeoForge's public API: every event, every applicable extension method and every system above has a
working route. What is left is beyond the API: the Mixin and access-transformer gaps in the table above
([KubePixel/kuberizon#4](https://github.com/KubePixel/kuberizon/issues/4)) and the porting roadmap
([KubePixel/kuberizon#5](https://github.com/KubePixel/kuberizon/issues/5)).
