# NeoForge parity: what Horizon has

Where Horizon stands against NeoForge 26.3's whole public API, for porting any full NeoForge mod (All The
Mods 10 is the real-world test pack). The live checklist of work in progress is the GitHub issue [NeoForge parity tracker](https://github.com/KubePixel/horizon/issues/2);
this page is the full picture and is updated when work lands.

✅ has a Horizon route that works · 🟡 partial · ❌ missing

Last updated: 2026-12-02.

## Core loader

| NeoForge system | Horizon equivalent | Status |
| --- | --- | --- |
| Mod loading (FML, `neoforge.mods.toml`, dependencies) | `horizon-mod.toml` manifest, dependency order | ✅ |
| Load phases (construct, common setup, load complete, IMC) | `Hooks::register`, first server reload, direct calls between mods ([load phases](modding/src/concepts/load-phases.md)) | ✅ |
| Event bus: all 389 NeoForge events | One hook per event, or a route through data, the API or load phases ([every event](neoforge-events-coverage.md), [routes](modding/src/reference/neoforge-events.md)) | 🟡 365 answered, 4 partial, 20 missing |
| Event bus: the 305 events ATM10's mods use | Same | ✅ 0 unanswered |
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
| Global loot modifiers | `Registrar::loot_modifier_type` plus `data/neoforge/loot_modifiers/global_loot_modifiers.json` and `data/<ns>/loot_modifiers/*.json`; also `loot_drops`, `loot_table_load`, loot functions and conditions | 🟡 data route runs at the `loot_drops` step (block, mob and use drops); conditions see the table, block, tool, explosion and a player flag; chest, fishing and `/loot` rolls and entity-predicate conditions are not covered yet |
| Biome modifiers | `biome_modifiers` | ✅ |
| Structure modifiers | Structures and biome hooks | 🟡 |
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
| Block | 60 | 39 | 17 | 3 | 1 |
| Block state | 57 | 37 | 16 | 3 | 1 |
| Item | 47 | 31 | 16 | 0 | 0 |
| Entity | 33 | 6 | 25 | 1 | 1 |
| Living entity | 6 | 0 | 6 | 0 | 0 |
| Block entity | 9 | 4 | 3 | 2 | 0 |
| Fluid | 9 | 4 | 5 | 0 | 0 |
| Menu and dispensible container | 2 | 1 | 1 | 0 | 0 |
| **Subtotal** | **223** | **122** | **89** | **9** | **3** |

The other 53 interfaces (including the new fluid-state one), grouped by area:

| Area | Methods | Covered | Partial | Missing | n/a |
| --- | ---: | ---: | ---: | ---: | ---: |
| Client: items, blocks, fluids, mob effects | 28 | 19 | 5 | 4 | 0 |
| Client: key mappings, font, locale, session | 14 | 9 | 4 | 1 | 0 |
| Client: rendering (render state, vertex consumer, block entity renderer) | 8 | 1 | 0 | 4 | 3 |
| Packet listeners, packet flow, player list, chunk cache | 17 | 10 | 4 | 0 | 3 |
| Byte buffer, holders, registries | 27 | 12 | 7 | 3 | 5 |
| Item stack and item properties | 38 | 25 | 12 | 0 | 1 |
| Level, block getter, player, server | 29 | 18 | 3 | 4 | 4 |
| Fluid state, bucket pickup, boat, rail, fallable, mob effect, attribute, command source | 28 | 13 | 14 | 0 | 1 |
| Data generation (tags, recipes, advancements, models), transformation | 32 | 0 | 0 | 0 | 32 |
| **Subtotal** | **221** | **107** | **49** | **16** | **49** |

| All 62 interfaces | Methods | Covered | Partial | Missing | n/a |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Total** | **444** | **229** | **138** | **25** | **52** |

## Client

| NeoForge system | Horizon equivalent | Status |
| --- | --- | --- |
| GUI layers | `register_gui_layers`, layer pre/draw/post hooks | ✅ |
| Key mappings | `register_key_mapping` | ✅ |
| Entity renderers and layers | `register_entity_renderers`, entity layers | ✅ |
| Block entity renderers | Block entity drawing parts | ✅ |
| Models (loaders, standalone, baking result) | Model loaders, standalone models, baking hooks | 🟡 |
| `ModelData` (dynamic block models) | — | ❌ blocked on design (needs public 26.3 docs) |
| Render pipelines and shaders | `register_render_pipelines`, shader params | ✅ |
| Particles (providers, groups) | `register_particle_providers`, particle groups | ✅ |
| Item decorations and tooltips | `item_decorations`, tooltip hooks | ✅ |
| Client extensions: effects (visibility, HUD and inventory icons) | Effect files and effect hooks | ✅ |
| Client extensions: blocks (hit and break particles, sounds) | Block part hooks | ✅ except dynamic tints |
| Client extensions: items (arm pose, bob, spread, scope, first-person overlay, hand transform, font) | Item part hooks and existing routes | ✅ / 🟡 |
| Client extensions: armour (layer tint, texture, dye) | `armor_layer_tint`, `armor_layer_texture` | ✅ custom 3D model ❌ |
| Client extensions: fluids (textures, tint, fog) | Fluid file and fluid models | ✅ |
| Map decoration renderers | `map_decorations` (sprites), `map_decoration_draw` (own drawing) | ✅ |
| Hidden neighbour faces (`hidesNeighborFace`) | — | ❌ the mesher's tables can't hold these answers |

## Beyond NeoForge (needed by Create)

| System | Status |
| --- | --- |
| Moving structures (contraptions) | ✅ core done, explosions break carried blocks, carried block entities drawn and synced |

## Real gaps

`ModelData`, custom armour 3D models, hidden neighbour faces, and about 20 extension methods tied to
engine internals (fire contact, landing particles, riders, entity revive, drop capture, fluid sounds,
item destruction by damage, glide damage).
