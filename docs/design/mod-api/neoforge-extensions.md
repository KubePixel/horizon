# NeoForge extension methods and Horizon

This page compares the public methods of all 62 of NeoForge 26.3's extension interfaces with what a Horizon mod can
answer today. It is the reference the Parts lane starts from: before proposing a new block or item hook, check
whether content data, a handle or an existing Part already answers the same question.

Read from NeoForge `26.3.0.101` (`neoforge-26.3.0.101-universal.jar`, `net.neoforged.neoforge.common.extensions`)
with `javap -p`, and from Horizon at commit `061a06c7b`. Method lists and parameter names are factual citations; no
NeoForge source or Javadoc is copied. Counts exclude each interface's private `self()` accessor.

## How to read the verdicts

| Verdict | Meaning |
| --- | --- |
| **Covered** | A mod can answer the same question for its own object, at the same moment, through content data, a handle or a Part method. |
| **Partial** | The game lets a mod answer something close, but one of these differs: the object (a global hook instead of a per-block/item method), the moment, the arguments, or the answer (a factor or notice where NeoForge returns a decision). |
| **Missing** | Neither data, a handle nor a hook exposes the question. |
| **n/a** | The method has no Horizon equivalent because the architecture removes its reason to exist. |

A **Part method** is a generated method on `BlockPart`, `ItemPart`, `BlockEntityPart`, `MenuPart` or `EntityPart`,
declared with `scope` in `crates/horizon-mod-vocab/src/hooks/<area>.rs`. A Part method runs only for the objects a
mod attached its part to. An **unscoped hook** in the same files is global: every mod hears it and filters by the
arguments itself. **Data** means a content declaration in `crates/horizon-mod-package/src/content.rs`, read into
the game through `crates/horizon-items/src/blocks.rs`. **Handle** means a value or reference type in
`crates/horizon-mod-vocab/src/` (`ItemStack`, `ItemResource`, `AttachmentStore`).

`EntityPart` exists today with goal and behavior registration, `spawn_cluster_size`, and `is_shearable` / `on_sheared` (`docs/modding/src/concepts/parts/entity-parts-and-mob-goals.md`).
It does not answer `IEntityExtension` methods; those are covered only where a global hook or a handle does.

## Counts

`python3 tools/neoforge_extension_counts.py` prints the totals table from the method verdicts below;
there is no snapshot to update.

Of the 60 block methods, 57 exist a second time with the state as receiver, so the state-extension counts are
the block counts minus three; see [`IBlockStateExtension`](#iblockstateextension). The block follow-up is
[arismoko/horizon#1038](https://github.com/arismoko/horizon/issues/1038) and the item follow-up is
[arismoko/horizon#1039](https://github.com/arismoko/horizon/issues/1039). Their groups were written from the earlier audit and
do not name every Missing row yet. Both predate hooks that have since landed, so some of their rows are narrower
or already answered; the last section lists what changed.

The earlier audit's counts included `self()` and folded the four `isInFluidType` overloads into one; this page
counts each declared public method, so the entity total is 33 rather than 30.

## `IBlockExtension`

Data fields are static values from a block's content declaration, inherited from its template when unset. They
answer the method for a mod block but cannot vary by level, position or entity. The engine's own copy of the
same facts is `StateFacts` in `crates/horizon-items/src/blocks.rs`.

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getFriction(state, level, pos, entity)` | Covered | `BlockPart::friction` (`hooks/friction.rs`) | Asked where an entity on the block reads its friction, with the entity's id and type and the position, from the block's own value; an answer that is not finite or is outside `0..=2` is dropped. Players, mobs, armor stands, items, experience orbs, boats and leads. The part answers from its inputs, without the level. |
| `hasDynamicLightEmission(state)` | Covered | `BlockProperties.dynamic_light` → `StateFacts.dynamic_light` | Content data, per block, not per state: it sits on the block's row, so every state of a declared block is asked and a block with mixed states pays for all of them. An undeclared block is never asked, where NeoForge's declaration only gates a chunk's first lighting. |
| `getLightEmission(state, level, pos)` | Covered | `BlockPart::light_emission` (`hooks/light_emission.rs`), for a block declaring `dynamic_light` | Asked with the position as a chunk comes in, as an edit sets the block and at `LevelRef::check_light` (`LevelLightEngine.checkBlock`), where vanilla's engine reads emission again, only on the thread that owns the level. A client also asks again for the sections a server's light update changed, at most once per cell per update, a Horizon addition. Not asked for the block's own rendered light, ambient occlusion or the spawn rule, which take the state's light, nor from a light worker. The answer is clamped to 15 at the engine, where NeoForge clamps only its light manager's stored value. Without `dynamic_light`, `BlockProperties.light` is static. |
| `ignitedByLava(state, level, pos, direction)` | Covered | `BlockPart::ignited_by_lava` (`hooks/ignited_by_lava.rs`) | Asked from the face toward the air lava would light, where `LavaFluid.isFlammable` reads it; with no answer the template's `IGNITED_BY_LAVA` state flag (`StateFacts`) decides. No content field sets it. |
| `isLadder(state, level, pos, entity)` | Covered | `BlockPart::is_ladder` (`hooks/is_ladder.rs`) | Asked of the block a living entity stands in, with the entity id, after the `#climbable` tag: the part's answer replaces the tag's, either way. Players and mobs; armor stands never ask. |
| `makesOpenTrapdoorAboveClimbable(state, level, pos, stateAbove)` | Covered | `BlockPart::makes_open_trapdoor_above_climbable` (`hooks/makes_open_trapdoor_above_climbable.rs`) | Asked of the block under an open trapdoor a living entity stands in, with its position and the trapdoor's state, once the trapdoor itself is not a ladder; starts with vanilla's answer, a ladder facing the trapdoor's way. Players and mobs; armor stands never ask. |
| `isBurning(state, level, pos)` | Covered | `BlockPart::is_burning` (`hooks/is_burning.rs`) | Asked of each block a player's, a mob's, a dropped item's, a projectile's (arrows, tridents, thrown projectiles) or a vehicle's (boats, minecarts) box touches, with the toucher's id and vanilla's answer (a fire or soul fire block): `true` burns the entity as fire does (ignition and `in_fire` damage, 1 for a block vanilla does not know), `false` makes a fire block harmless. Lava is the fluid's, not asked. |
| `canHarvestBlock(state, level, pos, player)` | Covered | `BlockPart::can_harvest_block` (`hooks/can_harvest_block.rs`) | Asked where `player_harvest_check` fires, before it: the global hook still hears and may change the part's answer. |
| `onDestroyedByPlayer(state, level, pos, player, stack, willHarvest, fluid)` | Covered | `BlockPart::on_destroyed_by_player` (`hooks/on_destroyed_by_player.rs`, version 2) | Asked in the player's break after `break_block` allowed it, before anything of the break changes the world, with the tool, whether the break harvests and the fluid state the cell holds. The part answers whether the block was destroyed (`Some(true)`: it removed the block itself, `Some(false)`: it stays) in place of all of `playerWillDestroy` (pot cracking, piglin anger, tripwire disarming, a creative shulker box's or beehive's drop) and the removal, and `None` keeps vanilla's. `willHarvest` is the tool's own answer; the mods' harvest listeners are asked once after the removal, of the adjusted state and the stack in the hand then, as vanilla does. |
| `onDestroyedByPushReaction(state, level, pos, direction, fluid)` | Covered | `BlockPart::on_destroyed_by_push_reaction` (`hooks/on_destroyed_by_push_reaction.rs`) | A notice in `PistonBaseBlock.moveBlocks` after the block dropped its resources and before the engine sets air, with the direction the blocks move, the cell's fluid state and a level host that writes and schedules ticks. The part answers the same question at the same moment as NeoForge's override. What it cannot do, a mod cannot do there either: every destroyed cell is the cell a pushed block or the piston arm moves into in the same move, and the engine overwrites it with that moving block straight after the call, so a block or fluid left in the cell would never be observable; the part's side effects (drops, particles, writes outside the move, scheduled ticks) all stand. |
| `getRespawnPosition(state, entityType, level, pos, angle)` | Covered | `BlockPart::respawn_position` (`hooks/respawn_position.rs`) | Asked on the server as the respawn point is resolved (and as a player leaves the End), starting from the bed's, anchor's or forced point's spot; `None` sends the player to the world spawn. Asked for any block, where NeoForge asks only beds; an anchor loses a charge only when the answer is a spot. The global `player_respawn_position` still hears the result. |
| `getExplosionResistance(state, level, pos, explosion)` | Covered | `BlockPart::explosion_resistance` (`hooks/explosion_resistance.rs`), over `BlockProperties.explosion_resistance` → `StateFacts.explosion_resistance` | Asked with the position and the `ExplosionStart` as a ray enters the block; the answer replaces the static value before the fluid's 100, and the anchor's water cell, a TNT minecart's rails and a dangerous wither skull's cap keep winning. A negative or non-finite answer is refused. |
| `getCloneItemStack(level, pos, state, includeData, player)` | Covered | `BlockPart::clone_item_stack` (`hooks/clone_item_stack.rs`) | `include_data` and the player are passed; leaving the stack unset keeps the game's item. |
| `addLandingEffects(state, level, pos, stateBelow, entity, count)` | Covered | `BlockPart::add_landing_effects` (`hooks/add_landing_effects.rs`) | Asked on the server where `LivingEntity.checkFallDamage`'s landing crumbs are drawn and sent (players, mobs, vehicles' riders), with the block landed on, its position and vanilla's count; `cancel` drops vanilla's crumbs for everyone. `entity` is the one that landed (a player, a mob, a vehicle's rider, a sniffer digging); `stateBelow` is not an argument. |
| `addRunningEffects(state, level, pos, entity)` | Covered | `BlockPart::add_running_effects` (`hooks/add_running_effects.rs`, version 2) | Asked on the client before each sprint-dust crumb from the block under a runner, with the runner (`entity`: the window's player or the mob's client copy; a rabbit's hop asks as well); `Flow::Cancel` skips vanilla's. |
| `playFallSound(state, level, pos, entity)` | Covered | `BlockPart::sound_type` (`hooks/sound_type.rs`, `cause` `Fall`) | Picks the event, volume and pitch of the one fall sound the game plays at the moment NeoForge asks, so a part chooses which sound its block makes, or none: a volume of 0 is an accepted answer (a test checks `playable`) and plays nothing audible. Not offered: playing several sounds, or a sound at another source or position, from the one answer; a mod that wants layered sounds plays the extra ones itself from the hook it already hears (a step, a landing, a placement). Asked for mobs; a player's block fall sound is not played yet ([arismoko/horizon#3178](https://github.com/arismoko/horizon/issues/3178)). |
| `playStepSound(state, level, pos, entity, volume, pitch)` | Covered | `BlockPart::sound_type` (`hooks/sound_type.rs`, `cause` `Step`) | Picks the event, volume and pitch of the one step sound the game plays at the moment NeoForge asks, so a part chooses which sound its block makes, or none: a volume of 0 is an accepted answer (a test checks `playable`) and plays nothing audible. Not offered: playing several sounds, or a sound at another source or position, from the one answer; a mod that wants layered sounds plays the extra ones itself from the hook it already hears (a step, a landing, a placement). |
| `canSustainPlant(state, level, pos, direction, plantState)` | Covered | `BlockPart::can_sustain_plant` (`hooks/can_sustain_plant.rs`) | The soil's answer for the plant above it (allow, deny or none), asked before the plant's `may_place_on`, which still answers for your plant. The direction is always up. |
| `onTreeGrow(state, level, posConsumer, random, pos, feature)` | Covered | `BlockPart::on_tree_grow` (`hooks/on_tree_grow.rs`) | Asked of the soil under each trunk column a trunk placer starts, in worldgen and when a sapling grows, with the tree's random: answer a state, none, or leave it to the tree's provider. The first worldgen Part method: no `Host`, a `WorldgenHost`. `feature` is left out: an inline tree feature has no key. |
| `isFertile(state, level, pos)` | Covered | `BlockPart::is_fertile` (`hooks/is_fertile.rs`) | The soil's `fertile` (starting at `moisture > 0`) for each `#grows_crops` block under a crop, stem or pitcher crop in `CropBlock.getGrowthSpeed`; a block outside the tag is never asked. |
| `getExpDrop(state, level, pos, blockEntity, breaker, tool)` | Covered | `BlockPart::exp_drop` (`hooks/exp_drop.rs`) | Asked in a player's break for the block's own parts, with the position, block entity, breaker and tool; the first answer replaces vanilla's sample (clamped to 0..=32767, none under silk touch) and the global `break_block` may still override it. |
| `rotate(state, level, pos, rotation)` | Covered | `BlockPart::rotate` (`hooks/rotate.rs`), a worldgen Part method | Asked as a structure template places each block, through `StateTransforms::rotate_at` (template placement in worldgen, `/place template` and the structure block, the legacy pieces' `placeBlock` and template filters, jigsaw blocks, and the host's template snapshots), with the already mirrored state, the position and the rotation. `rotated` starts at the table's answer (vanilla's, or the template's for a mod block); a state of another block or an unknown state is refused. The worldgen `context` has no `Host`; `state_with_property` is on it. Mirroring stays the template's. A moving structure landed with `level.land_structure` turns its states through the same call for a turn about Y. |
| `getEnchantPowerBonus(state, level, pos)` | Covered | `BlockPart::enchant_power_bonus` (`hooks/enchant_power_bonus.rs`, contract v2, both sides) | Offers query each bookshelf offset with a clear transmitter; the sum is truncated and a negative one counts as 0. Client enchant particles use the same power source: any nonzero answer is a provider, subject to the same transmitter check. Particle answers are cached once per state at world entry, parts reload and received-server-tag publication, after tags, rebound parts and tag-update listeners are published. This also rebuilds vanilla provider/transmitter answers without mods. Both hook positions are at the origin, so particle answers must be state-only; a mod answer change needs that rebuild. No dispatch occurs per frame. The provider tag supplies the vanilla default only. |
| `onNeighborChange(state, level, pos, fromPos)` | Covered | `BlockPart::on_neighbor_change` (`hooks/on_neighbor_change.rs`) | Heard on the server when a neighbouring block entity changes, is created or removed, after vanilla's comparator processing. |
| `shouldCheckWeakPower(state, level, pos, direction)` | Covered | `BlockPart::should_check_weak_power` (`hooks/should_check_weak_power.rs`) | The argument direction is the input side, as NeoForge's. |
| `getWeakChanges(state, level, pos)` | Covered | `BlockPart::weak_changes` (`hooks/weak_changes.rs`) | Whether the block hears block entity changes through an adjacent conductor; starts false. Server-side. |
| `getSoundType(state, level, pos, entity)` | Covered | `BlockPart::sound_type` (`hooks/sound_type.rs`) | Asked with the position, the entity (nullable: the stepping, landing, placing or digging one, none for a break or a dispenser's placement) and the sound about to play, on NeoForge's paths only: the step and combination step, a horse's step (at the block below a snow layer), a mob's fall, a block item's placement, the break event and a sniffer's digging. Not for the mining hit sound (its own client hook, `BlockPart::play_hit_sound`, below) or sculk growth; an answer with a volume or pitch that is not finite and at least 0, or an event that is not a `namespace:path` id, is dropped. The part answers from its inputs, without the level; `host.block_states().sound(state)` still reads the static type. |
| `getBeaconColorMultiplier(state, level, pos, beaconPos)` | Covered | `BlockPart::beacon_color_multiplier` (`hooks/beacon_color_multiplier.rs`) | Asked on both sides as a beacon builds its beam, with the beacon's position, starting from the stained glass or beacon colour; the beam keeps the answer's RGB and ignores alpha. |
| `getStateAtViewpoint(state, level, pos, viewpoint)` | Covered | `BlockPart::state_at_viewpoint` (`hooks/state_at_viewpoint.rs`) | Asked on the client for each block `Camera.getFluidInCamera` reads (the eye, the block above it, the near plane's centre and corners); the fluid and powder snow tests read the answer, so the fog, the fluid field of view and water vision follow it. |
| `getBlockPathType(state, level, pos, mob)` | Covered | `BlockPart::block_path_type` (`hooks/block_path_type.rs`) | Positional readonly-level query before all vanilla rules, including air. `Some` replaces classification; `None` declines to vanilla. No mob, matching NeoForge's null engine callers. Final static classification uses one server-level 4096-slot positional cache, shared by workers; matching sendBlockUpdated notifications or collisions invalidate it, not reload, time or chunk lifetime. Ordinary writes require real change, UPDATE_CLIENTS and full status at least BLOCK_TICKING; direct block-entity notifications clear unchanged state too. |
| `getAdjacentBlockPathType(state, level, pos, mob, pathType)` | Covered | `BlockPart::adjacent_block_path_type` (`hooks/adjacent_block_path_type.rs`) | Positional readonly-level query with the neighbour's own classified type; no mob, matching null engine callers. First `Some` ends the x/y/z scan, including an answer equal to the node's type; `None` keeps fluid then vanilla contributions. The node's own column is excluded. |
| `isSlimeBlock(state)` | Covered | `BlockPart::is_slime_block` (`hooks/block_sticky.rs`) | Server only, asked by the piston structure resolver for its slime-beside-honey rule. A piston moving a slime block still bounces the entities it pushes off vanilla's slime block alone. |
| `isStickyBlock(state)` | Covered | `BlockPart::is_sticky_block` (`hooks/block_sticky.rs`) | Server only, asked by the piston structure resolver; starts with vanilla's slime and honey. |
| `canStickTo(state, otherState)` | Covered | `BlockPart::can_stick_to` (`hooks/block_sticky.rs`) | The part of `state` answers; the resolver asks both sides and needs both to say yes. |
| `isFlammable(state, level, pos, direction)` | Covered | `BlockPart::fire_odds` (`hooks/fire_odds.rs`) | Flammable is ignite odds above zero, as `FireBlock.canBurn` reads it, so the odds answer it for each position and face; no separate predicate. |
| `getFireSpreadSpeed(state, level, pos, direction)` | Covered | `BlockPart::fire_odds` (`hooks/fire_odds.rs`) | Ignite/spread odds (the first element of `fire_odds`'s `(ignite, burn)` tuple) replace vanilla's table, with the block's position and the face toward the fire. |
| `getFlammability(state, level, pos, direction)` | Covered | `BlockPart::fire_odds` (`hooks/fire_odds.rs`) | Burn/destruction odds (the second element of `fire_odds`'s `(ignite, burn)` tuple) replace vanilla's table, with the block's position and the face toward the fire. |
| `onCaughtFire(state, level, pos, direction, igniter, stack)` | Covered | `BlockPart::on_caught_fire` (`hooks/on_caught_fire.rs`) | A notice with the block's state and the face toward the fire: after the burn roll and cancel gates in fire spread, and, for fire placed elsewhere, to each flammable neighbour of the new fire (lava, lightning, flint and steel or a fire charge, a dispenser's flint and steel) before it is written, and to a TNT block lit by an igniting item, a dispenser or a fire arrow. Writes at the spread position are overwritten and TNT primes afterward. No igniter or stack is passed. |
| `isFireSource(state, level, pos, direction)` | Covered | `BlockPart::is_fire_source` (`hooks/is_fire_source.rs`) | Asked of the block under a fire on each fire tick, before the dimension's `infiniburn` tag: yes makes the fire endless, no refuses a tagged block. The direction is always up. |
| `canEntityDestroy(state, level, pos, entity)` | Covered | `BlockPart::can_entity_destroy` (`hooks/can_entity_destroy.rs`) | Asked where vanilla asks its per-block rule (the wither's break, a dangerous skull's cap, the dragon's `checkWalls`, a zombie's door breaking at the goal start and again at the break, the turtle-egg goal's target), and at every mob block break the game applies: enderman pickup, door break, ravager leaves and crops, silverfish and rabbit crop raids. After the griefing gate and before `living_destroy_block`. A sheep eating grass and a burning mob's powder snow have no mob id at the break and are not asked. |
| `canDropFromExplosion(state, level, pos, explosion)` | Covered | `BlockPart::can_drop_from_explosion` (`hooks/can_drop_from_explosion.rs`) | Asked where `onExplosionHit` asks `Block.dropFromExplosion`; the answer gates the loot and `spawnAfterBreak`, and a TNT still primes. |
| `onBlockExploded(state, level, pos, explosion)` | Covered | `BlockPart::on_block_exploded` (`hooks/on_block_exploded.rs`) | A server notice per destroyed block after its loot and before the engine sets air, with a writable host, the live block entity and the `ExplosionStart`; the engine sets air even if the part wrote a block. |
| `collisionExtendsVertically(state, level, pos, entity)` | Covered | `BlockPart::collision_extends_vertically` (`hooks/collision_extends_vertically.rs`), block tags `minecraft:fences`, `minecraft:walls` | `Entity.getOnPos` asks the supporting block's parts after the tags (and fence gates) gave vanilla's answer, for the player and every mob: the part sets `extends` either way, with the block's position. The entity is not an argument (the support lookup is made from the entity's position alone); a mod also still adds blocks to the tags. |
| `shouldDisplayFluidOverlay(state, level, pos, fluid)` | Covered | `BlockPart::should_display_fluid_overlay_at` (`hooks/should_display_fluid_overlay_at.rs`) and the per-state `BlockPart::should_display_fluid_overlay` (`hooks/should_display_fluid_overlay.rs`) | Client side. The per-state hook is resolved per (state, fluid) at join and on `refresh_render_visibility` into a table the fluid mesher reads (the fluid asked as its source at amount 8 or its flowing form at amount 7; `overlay` starts with vanilla's `HalfTransparentBlock`/`LeavesBlock` test). The positional hook gets the position: the client thread asks it at the tick-end pass for a position that `request_model_data_update` named, and automatically for a position whose block has a part answering it (when written, when its chunk loads), starting from the per-state answer; the answers are stored per position in the copy-on-write per-section store, the mesh job captures them at dispatch and the fluid mesher reads them in place of the table, with no cost while no part answers (`docs/design/mod-api/model-data.md`, slice 10). |
| `getToolModifiedState(state, context, ability, simulate)` | Covered | `BlockPart::tool_modified_state` (`hooks/tool_modified_state.rs`) | Asked of the clicked block before the global `block_tool_modification`, with the vanilla result: the part allows, replaces or, cancelled, denies the action. `simulate` is `ToolUse::simulated`. Axe, shovel and hoe actions and a shovel dousing a campfire. |
| `isScaffolding(state, level, pos, entity)` | Covered | `BlockPart::is_scaffolding` (`hooks/is_scaffolding.rs`) | Asked of the block a player stands in where `LivingEntity.handleOnClimbable` decides whether a sneaking climber stops sliding down, after the block class's answer (a block built on `minecraft:scaffolding`'s template starts true): the part's answer replaces it, either way, with the entity id. The player only, as the slide is the player's; `IBlockStateExtension.isScaffolding` is the same part hook. |
| `hidesNeighborFace(level, pos, state, neighborState, direction)` | Covered | `register_face_hiders` (`hooks/register_face_hiders.rs`, native `FaceHider`), `register_face_hiding` (`hooks/register_face_hiding.rs`, declarative `FaceHidingRule`, native and wasm) | The mesher asks after its own culling tests (it can only hide more), for a neighbour face beside a block that has a hider, on the mesh worker with the captured level. A hider reads `level` and `pos` and is asked at most 20,000 times a section (past that the faces show); `pure_by_state` hiders are asked once per distinct states and direction and section. A rule is a table (blocks it hides, sides that hide) and works on wasm. Occlusion, light and section visibility are unchanged. Which of the two blocks NeoForge asks is unverified: Horizon asks the block that would do the hiding. |
| `supportsExternalFaceHiding(state)` | Covered | `FaceHider::supports_external_face_hiding` (native), `FaceHidingRule::accepts_external` (declarative) | Resolved once per state when the mesh tables build; a state that answers false is never asked about and its faces are never hidden by a neighbour. |
| `canBeHydrated(state, level, pos, fluid)` | Covered | `BlockPart::can_be_hydrated` (`hooks/can_be_hydrated.rs`) | The farmland's answer for each non-empty fluid in its 9×2×9 scan (with the fluid's position), `None` for the `#water` rule. The fluid's own side (`IFluidExtension.canHydrate`) is a fluid row. |
| `onBlockStateChange(level, pos, oldState, newState)` | Covered | `BlockPart::on_block_state_change` (`hooks/on_block_state_change.rs`, version 2) | Heard on both sides with a read-only `LevelSide` where `Level.setBlock` runs `updatePOIOnBlockStateChange`: after the client update, the neighbour updates and the neighbours' shape updates, only when the write held. The parts of the old state's block hear it, then those of the new state's block when the block changed. Applied local client predictions (including breaks and placements) carry `predicted: true`; server updates, settled corrections, piston replays and every server-side write carry `false`. Held server updates remain unheard until acknowledgement; a confirmation has no duplicate, a denial hears predicted-to-server once. Equal-state writes, unapplied guesses and world generation's writes are not heard. The global `block_changed` stays a separate, earlier server moment. |
| `getMapColor(state, level, pos, defaultColor)` | Covered | `BlockPart::map_color` (`hooks/map_color.rs`, pure per state, asked once a state per map update) and `BlockPart::map_color_at` (`hooks/map_color_at.rs`, positional, asked first at each scanned block) | The scan reads `StateFacts.map_color` and asks a part only for a state with one; with no part the scan pays nothing extra. A color above 61 is refused. |
| `getAppearance(state, level, pos, direction, neighborState, neighborPos)` | Covered | `BlockPart::block_appearance` (`hooks/block_appearance.rs`), asked through `level_block_appearance` | A part answers the state its block shows on a side; other mods ask the host read. Like NeoForge's, it does not change how the block draws. |
| `getPistonPushReaction(state)` | Covered | `BlockPart::piston_push_reaction`, `BlockProperties.push_reaction` | State-only override cached on both sides at load and reload; `None` preserves properties. |
| `isEmpty(state)` | n/a | — | NeoForge's chunk-section optimisation (an all-empty section stored as air); Horizon's sections need no such hint. |
| `getBubbleColumnDirection(state)` | Covered | `BlockPart::bubble_column_direction` (`hooks/bubble_column_direction.rs`), block tags `minecraft:enables_bubble_column_push_up`, `minecraft:enables_bubble_column_drag_down` | The server asks the block below the water after the tags gave vanilla's answer (`Up`, `Down` or `None`) wherever a column is built, scheduled or checked for survival (`level/tick.rs`, `shapes.rs`, `survive.rs`): the part sets the direction for its block per state, so a part can start a column over a block in neither tag or stop one over a tagged block. |
| `shouldHideAdjacentFluidFace(state, direction, fluid)` | Covered | `BlockPart::should_hide_adjacent_fluid_face_at` (`hooks/should_hide_adjacent_fluid_face_at.rs`) and the per-state `BlockPart::should_hide_adjacent_fluid_face` (`hooks/should_hide_adjacent_fluid_face.rs`) | Client side, in the same two forms as `shouldDisplayFluidOverlay`: a per-state table with one bit per direction, and a positional answer (every direction, every fluid, starting from the table's) stored per position and read by the fluid mesher in its place. `hidden` starts false and vanilla's same-fluid and occlusion tests apply first. |
| `getBounceRestitution(level, pos, state, entity)` | Covered | `BlockPart::bounce_restitution` (`hooks/bounce_restitution.rs`) | Asked for the player and the mobs on both sides, with the entity's level as a read-only `LevelSide` host, the entity, its type and the block's position. The answer must be pure because replayed ticks ask again: the same host and event inputs must give the same factor. Dropped items keep their own slime rule. `BlockPart::bounce_on` still edits the movement after the bounce. |
| `getRelocability(level, pos, state)` | Covered | `BlockPart::block_relocatable_in_level` (`hooks/block_relocatable_in_level.rs`) and `BlockPart::block_relocatable` (`hooks/block_relocatable.rs`, unchanged, `Host`) | The level form is asked first per cell of a moving structure's assembly and, on the server, for each block a piston's structure takes in (after the push reaction); the `Host` form is then asked at the assembly too, as before (a piston step has no `Host`). `false` from either keeps the block in place. |
| `canBeConnectedTo(state, direction, neighborBlock)` | Covered | `BlockPart::can_be_connected_to` (`hooks/can_be_connected_to.rs`) | The block being connected to answers, with its position, the connector's state, its rule (`ConnectionKind`), the direction toward it and its face's sturdiness, after the connector's vanilla rule (fences, walls, bars and panes ask). The connector's own `BlockPart::connects_to` (`hooks/connects_to.rs`) is asked after and has the last word; that order is Horizon's. |
| `getModelData(state, level, pos)` | Covered | `BlockPart::block_state_model_data` (`hooks/block_state_model_data.rs`), `BlockEntityPart::block_model_data` (`hooks/block_model_data.rs`) | Asked of the parts of the block's state at a position that asked with `request_model_data_update`, in the tick-end pass after the mod block entity there (if any) answered: the block supplements or overrides its entity's entries, and a block with no entity holds data. The position is not asked on placement; a mod requests it. The answer is a typed `ModelData` over properties registered with `register_model_properties`; a model reads it through `register_data_models` or `register_model_selectors`. |

## `IBlockStateExtension`

This interface repeats the block questions with the state as receiver instead of the first argument. All 57
methods are the same behaviours and take the same verdict as the `IBlockExtension` row of the same name, with
the parameters shifted by one. Three block methods have no state-receiver form:

| Block-only method | Verdict there |
| --- | --- |
| `getPistonPushReaction(state)` | Covered (`BlockPart::piston_push_reaction`, content `push_reaction`) |
| `getMapColor(state, level, pos, defaultColor)` | Covered (`BlockPart::map_color`, `map_color_at`, content `map_color`) |
| `makesOpenTrapdoorAboveClimbable(state, level, pos, stateAbove)` | Covered |

The handful of signature differences (`canStickTo` takes
the neighbour state; `getCloneItemStack` reorders its arguments; `getEnchantPowerBonus` takes a `LevelReader`)
do not change any verdict.

## `IItemExtension`

Item data is a 26.3 component patch over a vanilla template (`crates/horizon-mod-package/src/content.rs`),
which is the same place NeoForge's item components live. Reads are on `host` (`host/items.rs`) or on the owned
`ItemStack` / `ItemResource` values.

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `MutableDataComponentHolder`: `set`, `remove`, `update`, `applyComponents`, `copyFrom` | Covered | `ItemStack::set`, `remove`, `get`, `apply_components`, `copy_component_from`; `ItemPlace::edit` | `update` is `get` then `set`. Patch merges retain unrelated overrides and normalize damage atomically; copying preserves the source's own value/removal or clears the target override when the source inherits. Server-side `edit` writes the whole slot without changing its item/count or splitting one off, and a transaction abort restores it. [arismoko/horizon#3339](https://github.com/arismoko/horizon/issues/3339). |
| `getDefaultAttributeModifiers(stack)` | Covered | `ItemPart::default_attribute_modifiers` (`hooks/default_attribute_modifiers.rs`), `item_attribute_modifier` (`hooks/item_attribute_modifier.rs`) | The part edits the stack's modifiers (its own `minecraft:attribute_modifiers` or its item's) wherever the engine reads them: the wearer's equipment on both sides, mobs' gear choices and knockback, the attribute sync and the tooltip. It runs before the global `ItemAttributeModifierEvent`, which still sees and edits the result. It takes no `Host` (the readers have no game at hand) and a worn stack is asked again only when it changes, so answer from the stack alone. An item with no part costs one table lookup. |
| `onDroppedByPlayer(stack, player)` | Covered | `ItemPart::on_dropped_by_player` (`hooks/on_dropped_by_player.rs`) | Runs on the server where `ServerPlayer.drop(boolean)` starts, for the drop key, with the whole selected stack and whether all of it goes; a cancel keeps the stack in the slot (no item entity, no statistic, no `item_toss`) and sends a server's player the slot back. A menu's throw is not asked, as in NeoForge; the global `item_toss` still hears every toss the part allows. |
| `getHighlightTip(stack, name)` | Covered | `ItemPart::highlight_tip` (`hooks/highlight_tip.rs`) | The selected stack's name above the hotbar, starting from vanilla's styled hover name; asked once each client tick while the name shows. A tip that changes every tick doesn't restart the display timer. |
| `onItemUseFirst(stack, context)` | Covered | `ItemPart::on_item_use_first` (`hooks/on_item_use_first.rs`) | Runs after `use_item_on_block` let it through, before the block's own use. |
| `isPiglinCurrency(stack)` | Covered | `ItemPart::is_piglin_currency` (`hooks/is_piglin_currency.rs`) | Starts from vanilla's answer, which is the item `minecraft:gold_ingot` (`PiglinAi.BARTERING_ITEM`; 26.3 has no currency tag), and is asked where vanilla asks: a piglin wanting a stack on the ground, an adult taking one from the hand (and the client's prediction of that click), and the end of the admiring, where currency is bartered or lost to a hit. A ground stack is admired only when it is also `#piglin_loved`. Both sides. [arismoko/horizon#3226](https://github.com/arismoko/horizon/issues/3226). |
| `makesPiglinsNeutral(stack, entity)` | Covered | `ItemPart::makes_piglins_neutral` (`hooks/makes_piglins_neutral.rs`) | Starts from `#minecraft:piglin_safe_armor` (which content mods can already add to) for each stack in a player's armour slots, with the wearer, and may make a piece count or refuse a tagged one. Server-side. [arismoko/horizon#3226](https://github.com/arismoko/horizon/issues/3226). |
| `isCombineRepairable(stack)` | Covered | `ItemPart::is_combine_repairable` (`hooks/is_combine_repairable.rs`) | Asked for both stacks in `RepairItemRecipe.canCombine`, starting from vanilla's (the stack has durability); a `true` for a stack with no maximum damage is refused. The anvil's same-item combine keeps vanilla's test. Both sides, loop context, no `Host`. Which material repairs an item stays the `minecraft:repairable` component (`ItemResource::repairable`). |
| `getXpRepairRatio(stack)` | Covered | `ItemPart::xp_repair_ratio` (`hooks/xp_repair_ratio.rs`) | Asked in Mending's repair (`ExperienceOrb.repairPlayerItems`) for the picked item, with the ratio arriving as its `minecraft:repair_with_xp` repair per point. Server-side, read-only `Host`. |
| `onStopUsing(stack, entity, timeLeft)` | Covered | `ItemPart::on_stop_using` (`hooks/on_stop_using.rs`), `ItemPart::release_using` (`hooks/release_using.rs`) | Asked in the player's `stopUsingItem` (`stop_using_item`), the one place every end of a use passes: a release (after the vanilla release and `release_using`), a finished use, a swap to another item or slot, a stop, a brush. The part gets the stack, the user and the ticks left (`useItemRemaining`, 0 when the counter was already cleared). Both sides. A mob's use does not tell yet. |
| `onLeftClickEntity(stack, player, entity)` | Covered | `ItemPart::on_left_click_entity` (`hooks/item_attack.rs`) | Runs where `Player.attack` starts, after `attack_entity` let the blow through; a cancel leaves the target unhurt, with no `hurt_enemy` and no wear. |
| `getCraftingRemainder(instance)` | Covered | `ItemPart::crafting_remainder`, content `crafting_remainder` | The per-stack Part override replaces the data remainder in crafting, fuel and quick moves. |
| `getEntityLifespan(stack, level)` | Covered | `ItemPart::item_lifespan` (`hooks/item_lifespan.rs`), `item_expire` (`hooks/item_expire.rs`) | The item entity carries its own despawn age (`ItemEntity::lifespan`, 6000 by default): the server asks the item's parts once when the entity first ticks and uses the answer in its tick, its merge test and its expiry; `item_expire` still extends from that age. A client's prediction keeps 6000 for entities it did not ask about, and the answer is not saved: a reloaded item is asked again on its first tick. |
| `hasCustomEntity(stack)` | Covered | `ItemPart::create_item_entity` (`hooks/create_item_entity.rs`) | Asked of the item parts where a drop becomes an item entity (`add_item_entity`: block drops, `spawnAtLocation`, a player's throw, a dispenser's drop) on the server: a part that sets `entity_type` has a custom entity. The thrown-with-velocity and item-stack-merge spawners that bypass that function keep the item entity. |
| `createEntity(level, entity, stack)` | Covered | `ItemPart::create_item_entity` | The replacement is named by its mob type (`entity_type`, a content mod's or a vanilla one) and Horizon spawns it at the drop's position in the item's place; no item entity exists and `entity_join_level` hears the mob. A part cannot build the entity itself. |
| `onEntityItemUpdate(stack, itemEntity)` | Covered | `ItemPart::on_entity_item_update` (`hooks/on_entity_item_update.rs`) | Each server tick of a dropped item before its own tick, with an `ItemEntityRef`; `canceled` skips vanilla's tick as NeoForge's `true` does. |
| `doesSneakBypassUse(stack, level, pos, player)` | Covered | `ItemPart::does_sneak_bypass_use` (`hooks/does_sneak_bypass_use.rs`) | Asked at the sneak gate of a block click on both sides; the block is used when both hands bypass, an empty hand always does. The player is not passed. |
| `canEquip(stack, slot, entity)` | Covered | `ItemPart::can_equip` (`hooks/can_equip.rs`) | Starts as the stack's own `equippable` component's answer (slot and `allowed_entities`); the part sets it either way, with a read-only `Host` and the entity as a `LivingRef`. Asked for the player's armour slots (both menus), a dispenser's equip and a mob's pickup. The wasm generator supports a retained stack per guest instance and token-based borrowed asks; missing prepared exports refuse at load/registration. One dispense, menu input scope, or one mob’s pickup attempt shares its preparation across candidates. Scoped source revisions and identity generations invalidate stale asks and apply preconditions; no-listener paths convert nothing and add no entity lookup. Target type, position, living health/status and physical equipment reads reuse prepared values; other Host reads can allocate. |
| `getEquipmentSlot(stack)` | Covered | `ItemResource::equippable_slot`, `host.item_equippable_slot` | Read from the effective `equippable` component. |
| `getEquipSound(stack)` | Covered | `ItemPart::get_equip_sound` (`hooks/get_equip_sound.rs`) | `event.sound` starts as the stack's `equippable.equip_sound`; the part may set another sound id for the `event.slot` it is equipped in. Server-side, where the game plays equip sounds; a mod's own equip moment can ask it too. |
| `onEntitySwing(stack, entity, hand)` | Covered | `ItemPart::on_entity_swing` (`hooks/item_attack.rs`) | Runs where `LivingEntity.swing` starts, on both sides; a cancel starts no swing (no animation, no packet). |
| `getDamage(stack)` | Covered | `ItemStack::damage` | The stack's numeric damage override. |
| `getMaxDamage(stack)` | Covered | `host.stack_max_damage(&stack)`, `host.max_damage(item)` | `stack_max_damage` is `ItemStack.getMaxDamage` when damageable, else 0: the stack's own `minecraft:max_damage` over its item's default, 0 for an unbreakable stack. `max_damage` stays the item's default. Both sides. |
| `isDamaged(stack)` | Covered | `ItemStack::damage`, `damage_component` | Distinguishes explicit zero from absent. |
| `setDamage(stack, damage)` | Covered | `ItemPart::set_damage` (`hooks/set_damage.rs`) | Every engine write of a stack's damage goes through the item's parts and is kept inside `0..=max_damage`: tool and armour wear, mending, the glide wear, the anvil's and the grindstone's result (`Game::set_stack_damage`), the `/item modify` `set_damage` function (the same funnel), a loot table's `set_damage` function (both loot engines, through `horizon_world::native_load_hooks::loot_set_damage`) and the repair recipe's crafting result (`native_client_hooks::set_damage`). `set_damage_command_tests` runs each through the real route: `/item modify`, a table rolled by `/loot replace` and a crafting grid. An item with no part stores what was asked and pays one table lookup. A mod's own `ItemStack::set_damage` stores what the mod asks and is not asked; a stack decoded from saved components or an explicit `damage` component is data, not a write. |
| `canPerformAction(instance, ability)` | Covered | `ItemPart::can_perform_action` (`hooks/can_perform_action.rs`), `block_tool_modification` (`hooks/block_tool_modification.rs`) | The part answers per stack and per plain, case-sensitive ability name, starting from vanilla's answer: `shield_block` (a raised item blocking attacks, its use time and animation), `shears_harvest` (sheep, mooshroom, snow golem, bogged, bee nests, a dispenser's shears), `shears_carve` (a pumpkin), and at each tool-modification call site `axe_strip`, `axe_scrape`, `axe_wax_off`, `shovel_flatten`, `shovel_douse` and `hoe_till` (vanilla's answer is whether the tool makes a state; a denial ends the action before the block's `tool_modified_state` part and `block_tool_modification` hear it). Every other ability is asked at the engine's own action: `sword_sweep` (the sweep attack decision), `brush_brush` (a brush's start, its ticks, a dispenser's brush), `fishing_rod_cast`, `trident_throw` (start and release; riptide is the same ability), `firestarter_light` (flint and steel or a fire charge on a block, on TNT and on a sulfur cube, a dispenser's flint and steel), `spyglass_scope`, `shears_dig` (the wear shears take mining), `shears_disarm` (breaking a tripwire), `shears_remove_armor` (a tamed wolf's armor), `shears_trim` (cropping a growing plant's head). A grant lets a mod item do the action as the vanilla item does it; a denial stops it. Nothing is left without a Horizon action. [arismoko/horizon#1039](https://github.com/arismoko/horizon/issues/1039). |
| `getMaxStackSize(stack)` | Covered | `host.stack_max_stack_size(&stack)`, `host.max_stack_size(item)` | `stack_max_stack_size` is `ItemStack.getMaxStackSize`: the stack's own `max_stack_size` over its item's default (a removed component is 1). `max_stack_size` stays the item's default; invalid values are refused at the write. Both sides. |
| `isPrimaryItemFor(stack, enchantment)` | Covered | `ItemPart::is_primary_item_for` (`hooks/is_primary_item_for.rs`) | Starts from `Enchantment.isPrimaryItem`. Asked once per item and enchantment when parts install, with the item's default stack, because selection runs inside the loot, trade and spawn-gear rolls; the table's offers, loot `enchant_with_levels`, trades and spawn gear read the stored answers. Per item, not per stack. Server-side, read-only `Host`. |
| `supportsEnchantment(stack, enchantment)` | Covered | `ItemPart::supports_enchantment` (`hooks/supports_enchantment.rs`), `host.enchantment_supports` | Asked per item and enchantment: the parts of each item answer once per registered enchantment when parts install (world open, `/reload`), from the item's default stack, and `Enchantments::can_enchant` reads the stored answers: `/enchant`, the anvil's merge and a merchant's book trades, on both sides. The enchanting table's offers ask `is_primary_item_for`. An enchanted book keeps the callers' own rule (every enchantment). `host.enchantment_supports` reads the same answer. |
| `getEnchantmentLevel(instance, enchantment)` | Covered | `get_enchantment_level` (`hooks/get_enchantment_level.rs`), `get_enchantment_level_for` (`hooks/get_enchantment_level_for.rs`) | The original hook and its three-argument `native_get_enchantment_level` are unchanged. The additive `get_enchantment_level_for` event carries `owner: Option<EntityRef>` and `mod_slot: Option<&str>`; a mod that knows the wearer calls `native_get_enchantment_level_for` from its own equip moment. This change alone does not give a worn curio a per-wearer Fortune or Looting level — the mod must call that entry point explicitly. |
| `getAllEnchantments(stack, lookup)` | Covered | `get_enchantment_level` with no target | The hook's `target` is `None` for every-enchantment reads. |
| `shouldCauseReequipAnimation(stack, oldStack, equipped)` | Covered | `ItemPart::should_cause_reequip_animation` (`hooks/should_cause_reequip_animation.rs`), `should_cause_reequip_animation_in_slot` (`hooks/should_cause_reequip_animation_in_slot.rs`) | Asked in `FirstPersonHandsAndItems.tick` for each hand whose shown stack differs from the held one by slot or by value, starting from `!shouldInstantlyReplaceVisibleItem`; `equipped` is read as `slot_changed` (the held stack came from another slot). An empty hand isn't asked. The additive `should_cause_reequip_animation_in_slot` hook, a global one, is asked right after, with the slot name (`mainhand`/`offhand`) and the first hook's answer; the original hook's fields are unchanged. |
| `shouldCauseBlockBreakReset(oldStack, newStack)` | Covered | `ItemPart::should_cause_block_break_reset` (`hooks/should_cause_block_break_reset.rs`) | `MultiPlayerGameMode.sameDestroyTarget`'s item half, single player and a server's client alike: the break keeps its stack and the part of that stack's item may overturn `!isSameItemSameComponents`. |
| `canContinueUsing(stack, otherStack)` | Covered | `ItemPart::can_continue_using` (`hooks/can_continue_using.rs`) | Asked every tick of the player's use in `updatingUsingItem`, of the parts of the stack now in the using hand, with the stack the use began with, starting from vanilla's same-item test; `true` keeps a use going across another item, `false` ends it. A mob's use keeps vanilla's test. |
| `getCreatorModId(registries, stack)` | Covered | `ItemPart::creator_mod_id` (`hooks/creator_mod_id.rs`), read by `ItemResource::creator_mod_id` | Both sides, from the stack alone. The answer arrives as the item id's namespace; a part sets another mod or none. An item without a part costs one table lookup. |
| `onAnimalArmorTick(stack, level, mob)` | Covered | `ItemPart::animal_armor_tick` (`hooks/animal_armor_tick.rs`) | Once each running server tick for each living mob of the level in place wearing body armour, with the mob and its type. |
| `damageItem(stack, amount, entity, onBreak)` | Covered | `ItemPart::damage_item` (`hooks/damage_item.rs`) | Runs on the server for the parts of the worn item, after Unbreaking, on every wear path (a player's tools, armour and shield, a dispenser's tool, a mob's armour). The part gets the stack, the wearing or using entity (`None` for a dispenser's tool) and the amount about to be lost, and changes it (0 or less leaves the item whole), cancels the wear, or sets `break_now` to break the item whatever durability is left, the Horizon form of calling `onBroken`. |
| `onDestroyed(itemEntity, source)` | Covered | `ItemPart::item_destroyed` (`hooks/item_destroyed.rs`) | Told on the server with the stack, the damage type id and the item entity's id when a dropped item's health reaches zero (fire, lava, cactus, an explosion, `/damage`, lightning), before the entity is removed; not on despawn, void or merge. A hurt or an explosion tells it with the entity still in the level; told from the item's own tick the tick holds the items out of their list, so a read by id may not find it. |
| `isGazeDisguise(stack, player, target)` | Covered | `ItemPart::is_gaze_disguise` (`hooks/is_gaze_disguise.rs`), item tag `minecraft:gaze_disguise_equipment` | Asked once per item when parts install, from the item's default stack, starting from the tag's answer; the stare checks of endermen and creakings (which run with no `Game`) read the stored per-item answer (`item_flags`). It is per item, not per stack or per target mob, and an item with no part keeps the tag's answer. |
| `canWalkOnPowderedSnow(stack, entity)` | Covered | `ItemPart::can_walk_on_powdered_snow` (`hooks/can_walk_on_powdered_snow.rs`) | Players' feet slot are asked per stack on both sides; mobs and armor stands read a per-item answer stored when parts install (the part is asked with the item's default stack, from vanilla's leather-boots answer), where their motion decided it. |
| `isDamageable(stack)` | Covered | `ItemResource::damageable(host)` | Reads the effective components: `minecraft:max_damage` and `minecraft:damage` present, `minecraft:unbreakable` absent. |
| `getSweepHitBox(stack, player, target)` | Covered | `ItemPart::sweep_hit_box` (`hooks/sweep_hit_box.rs`) | Answers the box from the weapon stack, the struck target's box, the attacker (`player`) and the struck entity (`target`, `None` when the game has none). |
| `isNotReplaceableByPickAction(stack, player, slot)` | Covered | `ItemPart::is_not_replaceable_by_pick_action` (`hooks/is_not_replaceable_by_pick_action.rs`) | Asked in `getSuitableHotbarSlot`'s second pass for each hotbar stack from the selected slot until one answers `false`, starting from vanilla's (enchanted). The host's own pick and its guests'. Server-side, read-only `Host`. |
| `canGrindstoneRepair(stack)` | Covered | `ItemPart::can_grindstone_repair` (`hooks/can_grindstone_repair.rs`) | Asked in `GrindstoneMenu.mergeItems` for the top of two same-item inputs, and by the input slots' `mayPlace`, starting from vanilla's (damageable). Both sides, loop context, no `Host`. `grindstone_place` still edits the finished result. |
| `canBeHurtBy(stack, source)` | Covered | `ItemPart::can_be_hurt_by` (`hooks/can_be_hurt_by.rs`) | Asked at `ItemStack.canBeHurtBy`: dropped items under any damage and worn armour wear; the answer gets the damage type, not the whole source. |
| `applyEnchantments(stack, enchantments)` | Covered | `ItemPart::apply_enchantments` (`hooks/apply_enchantments.rs`) | Asked at the enchanting table (`EnchantmentMenu.clickMenuButton`) with the chosen list; `result` starts from vanilla's and goes through the stack boundary, and a count other than the input's is refused. Loot, trades and spawn gear don't ask. Server-side, read-only `Host`. |
| `canFitInsideContainerItems(stack)` | Covered | `ItemPart::can_fit_inside_container_items` (`hooks/can_fit_inside_container_items.rs`) | One entry point, starting from vanilla's (not a shulker box), asked by a shulker box's slots, bundles (clicks and `/item` contents) and a mod's item slots. A hopper filling a shulker box doesn't ask, as in vanilla. Both sides, loop context, no `Host`. |
| `onGlideDamage(stack, entity, slot)` | Covered | `ItemPart::glide_damage` (`hooks/glide_damage.rs`) | Asked on the server where the once-per-second glide wear is taken (the window's player and LAN guests), with the stack, its slot name, the wearer (`entity`) and the points vanilla takes (`damage`, 1): replace it, or set 0 to cancel. |

## `IEntityExtension`

`EntityPart` carries a few `IEntityExtension` methods (rider seating, level lifecycle), so the rest of
entity coverage is data, handles and global hooks. On the server a mod can act on entities through `EntityRef` and `AttachmentStore`.

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `captureDrops()` | Covered | `host.entity_capture_drops`, `host.entity_take_captured_drops` | Start a capture for one entity, take the stacks later (the method's collection is the returned list). It catches what the entity spawns through `Entity.spawnAtLocation` (shearing, unequipped saddle or body block, a dropped lead, a golem's preserved equipment, a brushed scute, a broken boat's, minecart's or item frame's items, a mod's `entity_spawn_at_location`); a dying mob's death loot stays `living_drops`. |
| `captureDrops(collection)` | Covered | `host.entity_capture_drops`, `host.entity_take_captured_drops` | Same. |
| `getPersistentData()` | Covered | `AttachmentStore`, `AttachmentHolder::Entity` | Saved and synced attachments replace the writable compound; the data is typed, not raw NBT. |
| `shouldRiderSit()` | Covered | `rider_sits` (`hooks/rider_sits.rs`), `horizon:rider_poses` | Entity part method asked of the vehicle's type for each rider the game draws; a rider it stands up is drawn in its off-vehicle pose. Mobs and the local player ask their own parts. A LAN or Horizon server asks the part for every rider it hosts (guests and mobs) and tells its Horizon clients the standing ones in the clientbound payload `horizon:rider_poses` (the whole set, sent when it or the guest count changes), so every window draws another player standing or sitting by the vehicle part; a vanilla guest never gets the payload and keeps vanilla's sitting pose, and the wire to vanilla clients is unchanged. Draw-only: box, seat and dismount are unchanged. |
| `canRiderInteract()` | Covered | `rider_can_interact` (`hooks/rider_can_interact.rs`) | Entity part method asked of the vehicle's type wherever the game checks `isHandsBusy` for the local player (use and attack clicks); false makes the clicks do nothing. The host also asks it for each guest's vehicle when the guest's use-item, use-on-block, entity-use and attack requests arrive, and refuses them, so no rider can click around the answer. |
| `canBeRiddenUnderFluidType(type, rider)` | Covered | `rider_under_fluid` (`hooks/rider_under_fluid.rs`); the `minecraft:dismounts_underwater` entity type tag (data) | Entity part method asked of the vehicle's type each tick a rider's eyes are in water (player and mobs), with the rider, `fluid` (`minecraft:water`, the one fluid 26.3 checks) and vanilla's answer from the tag: set `stays` true to keep the rider on, false to throw it off. |
| `canTrample(level, state, pos, distance)` | Covered | `EntityPart::entity_can_trample` (`hooks/entity_can_trample.rs`), `farmland_trample` | Entity part method asked of the landing entity's type (player and mobs, server) on every landing on farmland, after the fall roll is drawn: `can_trample` arrives as vanilla's answer (roll, living, spawn protection or mob griefing, box size) and a part may set it either way. Then the global `farmland_trample` event may still cancel. A type with no part costs one table lookup. |
| `getClassification(includeVehicles)` | Covered | `EntityPart::classification` (`hooks/classification.rs`), `host.entity_classification` | Entity part method asked of the entity's type where `host.entity_classification` computes the answer (mobs and general entity rows): `category` arrives as the type's own, change it for this entity. Natural spawning's per-category caps still count by the type's category; `includeVehicles` has no meaning (a mod reads the vehicle through its handle). |
| `isAddedToLevel()` | Covered | `host.entity_added_to_level`, `entity_join_level` / `entity_leave_level` | The game tracks the state and the handle answers it at any time. |
| `onAddedToLevel()` | Covered | `EntityPart::added_to_level` (`hooks/added_to_level.rs`) | Entity part method asked of the entity's type right after `entity_join_level` when no mod kept it out, with its handle resolving. Cannot cancel (the global event does). Server-side, read-only `Host`. |
| `onRemovedFromLevel()` | Covered | `EntityPart::removed_from_level` (`hooks/removed_from_level.rs`) | Entity part method asked of the entity's type with `entity_leave_level`, for entities whose join was told; gets the entity id (the handle no longer resolves). Server-side, read-only `Host`. |
| `revive()` | n/a | — | Removal is final in Horizon's model: the handle stops resolving at the call, passengers get off, `entity_leave_level` has been heard and the entry is swept shortly after, so there is nothing left to un-remove. A mod that wants the entity back spawns a new one (its saved attachments can be copied across). |
| `isMultipartEntity()` | Covered | `EntityPart::hit_parts`, `host.entity_is_multipart(entity)` | Entity part method asked of the entity's type once a tick: it declares hitbox parts (name, offset, size, hittable) as a pure function of the entity. `host.entity_is_multipart` is true for the dragon and for an entity with a hittable part. Crosshair picking, melee, arrow and trident hits and the F3+B outline use the boxes on both sides of a Horizon-to-Horizon game (nothing extra is sent; a vanilla client sees the parent). A part wins over the parent's own box. |
| `getParts()` | Covered | `EntityPart::hit_parts`, `EntityPart::hurt_part`, `host.entity_parts(entity)` | A mod entity's parts are boxes, not entities: the mod's own `hit_parts` is the list, and `hurt_part(entity, part, amount)` is told which part a melee blow or a projectile (an arrow, trident, snowball, thrown item, fireball, llama spit, shulker bullet) hit struck and returns the damage (0 cancels). The struck part is the box within the projectile's own hit margin of where it stopped; a hit of 0 damage (snowball, egg, pearl) is not asked. `host.entity_parts` still lists the dragon's eight part handles. |
| `getFluidTypeHeight(type)` | Covered | `host.entity_fluid_heights` | Each fluid the entity touched with its height, highest first, from its last fluid update; the mod applies its own state, type or predicate test to the list. Water, lava and mod fluids (a mob lists the first four it is in). Both sides. |
| `getMaxHeightFluidType()` | Covered | `host.entity_fluid_heights` | Each fluid the entity touched with its height, highest first, from its last fluid update; the mod applies its own state, type or predicate test to the list. Water, lava and mod fluids (a mob lists the first four it is in). Both sides. |
| `isInFluidType(state)` | Covered | `host.entity_fluid_heights` | Each fluid the entity touched with its height, highest first, from its last fluid update; the mod applies its own state, type or predicate test to the list. Water, lava and mod fluids (a mob lists the first four it is in). Both sides. |
| `isInFluidType(type)` | Covered | `host.entity_fluid_heights` | Each fluid the entity touched with its height, highest first, from its last fluid update; the mod applies its own state, type or predicate test to the list. Water, lava and mod fluids (a mob lists the first four it is in). Both sides. |
| `isInFluidType(predicate)` | Covered | `host.entity_fluid_heights` | Each fluid the entity touched with its height, highest first, from its last fluid update; the mod applies its own state, type or predicate test to the list. Water, lava and mod fluids (a mob lists the first four it is in). Both sides. |
| `isInFluidType()` | Covered | `host.entity_fluid_heights` | Each fluid the entity touched with its height, highest first, from its last fluid update; the mod applies its own state, type or predicate test to the list. Water, lava and mod fluids (a mob lists the first four it is in). Both sides. |
| `getFirstEyeInFluidType()` | Covered | `host.entity_eye_fluid` | The fluid at the eyes from the last fluid update (a mod fluid's id too); `isEyeInFluidType` compares it. Both sides: predicted for the local player, the last client update for tracked entities. |
| `isEyeInFluidType(type)` | Covered | `host.entity_eye_fluid` | The fluid at the eyes from the last fluid update (a mod fluid's id too); `isEyeInFluidType` compares it. Both sides: predicted for the local player, the last client update for tracked entities. |
| `canStartSwimming()` | Covered | `EntityPart::can_start_swimming` (`hooks/can_start_swimming.rs`); `can_swim_in_fluid` (players) | Mobs: entity part method asked once a tick while the mob is in a fluid, with the fluid's answer in `swims` (water, or a mod fluid declaring `can_swim`); false makes the mob move as in air, true makes it swim in lava. A player's admission is the global `can_swim_in_fluid`, which also gets `kind` `minecraft:player`. |
| `getFluidMotionScale(type)` | Covered | `EntityPart::fluid_motion_scale` (`hooks/fluid_motion_scale.rs`); `WorldFluid.motion_scale`; `fluid_flow` | Mobs: entity part method asked once a tick while in a fluid with the fluid's `motion_scale` (water 0.014) in `scale`; the swimming stroke is scaled by it over 0.014. Players keep the fluid's scale (`fluid_flow` edits the current for every entity). |
| `isPushedByFluid(type)` | Covered | `WorldFluid.can_push_entity`, `FluidTypeProperties.can_push_entity` | Per fluid, as the player, mobs, items, orbs and arrows read it: a mod fluid declares it (default off) and its current pushes with its `motion_scale`; the deepest pushing mod fluid's scale serves all at once. A per-entity override is not asked. |
| `canSwimInFluidType(type)` | Covered | `WorldFluid.can_swim`, `FluidTypeProperties.can_swim` | Per fluid: a sprinting player swims in a mod fluid that declares it (swim flag, sneak-to-dive, swim physics), without a mod listening to `can_swim_in_fluid`; a mob in it moves as in water (drag, floating up where vanilla floats, the stroke scaled by `motion_scale` over water's 0.014). |
| `canFluidExtinguish(type)` | Covered | `WorldFluid.can_extinguish`, `FluidTypeProperties.can_extinguish` | Per fluid: a mod fluid that declares it puts out a burning player, mob or arrow touching it. |
| `getFluidFallDistanceModifier(type)` | Covered | `WorldFluid.fall_distance_modifier`, `FluidTypeProperties.fall_distance_modifier` | Per fluid: each tick in a mod fluid multiplies the fall (the smallest of those it is in; 0 resets it) for the player, mobs and anything on the shared fluid tick (arrows). |
| `canHydrateInFluidType(type)` | Covered | `WorldFluid.can_hydrate`, `FluidTypeProperties.can_hydrate` | Per fluid: farmland's moisture scan counts a mod fluid that declares it, after the block's `can_be_hydrated` part. |
| `getSoundFromFluidType(type, action)` | Covered | `WorldFluid.swim_sound`, `WorldFluid.splash_sound`; bucket sounds `bucket_fill_sound`, `bucket_empty_sound` | Per-fluid data in the fluid file (namespaced sound event ids). A player or mob that enters a mod fluid plays its `splash_sound` with water's splash particles and pitch draws, and strokes in it (or its footsteps there) play its `swim_sound` in place of the swim sound; none keeps vanilla's. Items, arrows and boats do not play them. |
| `sendPairingData(player, consumer)` | Covered | `EntityPart::send_pairing_data` (`hooks/send_pairing_data.rs`), `PlayerRef::send_payload` | Entity part method asked of the tracked entity's type with `player_start_tracking`, for the player that started tracking it (id, uuid, name); the mod sends its payload with `PlayerRef::send_payload`. It arrives after the spawn packets rather than bundled with them. |
| `copyAttachmentsFrom(entity, wasDeath)` | Covered | `EntityPart::copy_attachments_from` (`hooks/copy_attachments_from.rs`); attachment store copy rules | The store's rules run first (player respawn keeps `copy_on_death` entries, dimension change keeps all, mob conversion copies every entry with a codec); then the new entity's type's parts are told (`from` id, `was_death`) and may copy or reset a value. Players (death respawn, level change) and converted mobs. |
| `getBlockBounciness(pos, state)` | Covered | `EntityPart::block_bounciness` (`hooks/block_bounciness.rs`); `BlockPart::bounce_restitution` | Entity part method asked of the entity's type (player and mobs, both sides) right after the block's `bounce_restitution` parts, with the factor so far; the entity takes the larger of it and its own bounciness as before. Must be pure: it is asked again when a move is replayed. |

## `ILivingEntityExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `canSwimInFluidType(type)` | Covered | `EntityPart::entity_can_swim_in_fluid` (`hooks/entity_can_swim_in_fluid.rs`), `can_swim_in_fluid`, `FluidTypeProperties.can_swim` | The player's admission per fluid (source or flowing): the fluid's answer, the global hook, then the player type's parts, in the movement loop (client prediction and server replay). A mob's swim answer is the entity part method `can_start_swimming` (and `fluid_motion_scale` for its stroke), asked of the mob's type. |
| `jumpInFluid(type)` | Covered | `EntityPart::entity_fluid_vertical` (`hooks/entity_fluid_vertical.rs`), `living_fluid_vertical` | Entity part method asked of the entity's type after the global hook, where a jump in water or lava adds its speed (player and mobs, both sides, replayed ticks too): `speed` arrives as vanilla's. A magma cube's lava hop is not asked. A type with no part costs one table lookup. |
| `sinkInFluid(type)` | Covered | `EntityPart::entity_fluid_vertical` (`sinking` true) | The sneaking player's sink; mobs have no sink step in 26.3. |
| `canDrownInFluidType(type)` | Covered | `EntityPart::entity_can_drown_in_fluid` (`hooks/entity_can_drown_in_fluid.rs`), `living_drown`, `FluidTypeProperties.can_drown` | Entity part method asked of the type for each fluid at the eyes of a player or a generic-air mob (water, or a mod fluid), with the fluid's answer; flip it to breathe in water or drown in a fluid that does not drown. Water animals, axolotls and nautiluses keep their own air logic. The global drown event still changes damage. |
| `moveInFluid(type, movement, fallDistance)` | Covered | `entity_fluid_travel` (`hooks/entity_fluid_travel.rs`), `living_fluid_travel` | Entity part method asked of the entity type before the player's or a mob's in-fluid travel step (water, or lava when not in water), with the travel input and velocity: setting `after_drag` replaces the whole step (the entity moves by the velocity the part leaves and its velocity afterwards is multiplied by the factors), and the global `living_fluid_travel` value edits still shape a step that is not replaced. A pure function of its inputs, so replayed ticks agree. Diverges from NeoForge: the part returns the motion, it does not call `Entity.move`. A mob in a mod fluid is asked as `minecraft:water`; custom fluids have no travel lane of their own. |
| `onDamageTaken(container)` | Covered | `EntityPart::on_damage_taken` (`hooks/on_damage_taken.rs`) | Told to the parts of the hurt entity's own type, at the moment of `living_damage_post` (once per hit that passed the incoming event and the cooldown, health damage 0 when none was taken); an entity type with no part costs one table lookup. The global `living_damage_post` stays. |

## Player reach and flight

| Method | Verdict | Horizon route |
| --- | --- | --- |
| server reach (`Player.canInteractWithEntity`, `isWithinAttackRange`) | **Covered** | `player_within_entity_reach(player, entity, EntityReach)`, both sides (local player only on a client, using its predicted eyes and synced range/main hand against the displayed target box): eyes to the closest point of the entity's box (0 inside it, no ray, no fallback). `Interact` strict below (range + 3)², `Container` strict below (range + 4)², `Attack` inclusive within [min − margin − 3, max + margin + 3] from the main hand's `attack_range`, else 0 to the range. None across levels or for an entity whose box Horizon doesn't keep. |
| `mayFly()` | **Covered** | `player_may_fly(player)`, both sides: the `mayfly` ability. Horizon has no creative-flight attribute yet, so nothing is OR'd in. |

## `IBlockEntityExtension`

Block entity parts are attached with `r.block_entity_part`; `BlockEntityPart` extends `BlockPart` and carries the
block-entity hooks (`crates/horizon-mod-vocab/src/hooks/` with `scope = "block_entity"`). Saved data and attachments
are reachable through `BlockEntityRef`.

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `onDataPacket(connection, input)` | Covered | `BlockEntityPart::block_entity_receive_tag` (`hooks/block_entity_receive_tag.rs`), then `block_entity_data_received` | The part is given the arriving update-packet tag (`source` `UpdatePacket`) with the entity's data as it is, before the engine merges it, and answers what the data becomes: a merge of its own, a replacement, the entity's own data to ignore the tag, or nothing for the engine's merge. `block_entity_data_received` is still told afterwards with the resulting data, for mods that only watch. Gated as that notice is: a matching mod block entity the client made, on a valid holder, once per accepted tag. Vanilla block entities keep the engine's decoder. |
| `handleUpdateTag(input)` | Covered | `BlockEntityPart::block_entity_receive_tag` | Same hook with `source` `Chunk` for the tag a chunk packet carries (an empty chunk compound sends none), at the same moment and with the same reach as `onDataPacket`. |
| `getPersistentData()` | Covered | `AttachmentStore`, `AttachmentHolder::BlockEntity` | Typed saved/synced attachments replace the writable compound. |
| `onChunkUnloaded()` | Covered | `BlockEntityPart::on_chunk_unloaded` (`hooks/on_chunk_unloaded.rs`) | Once per mod block entity of an unloading chunk, on each side holding it, before it is dropped; not when the world closes. |
| `onLoad()` | Covered | `BlockEntityPart::block_entity_on_load` (`hooks/block_entity_on_load.rs`) | Told per instance after its saved data is applied and before it ticks, for fresh placement and client chunk instances too. |
| `requestModelDataUpdate()` | Covered | `Host::request_model_data_update` (`host/client_render.rs`) | Queues the position; at the end of the client tick the entity is asked once and, if its data changed, the section (and the neighbours across a border) remeshes. Equal data remeshes nothing. |
| `getModelData()` | Covered | `BlockEntityPart::block_model_data` (`hooks/block_model_data.rs`) | The entity's answer, pushed as `ModelEntry` values of typed properties (`Bool`, `Int`, `Float`, `Enum`, `Bits`, `Str`, `Ref`) rather than arbitrary objects; at most 16 properties and 256 bytes a position. The mesh worker picks models from it: declaratively with `register_data_models` (native and wasm), or with a native `ModelSelector` from `register_model_selectors`. |
| `invalidateCapabilities()` | Covered | `LevelRef::invalidate_capabilities` (`crates/horizon-mod-vocab/src/host/levels.rs`) | `level.invalidate_capabilities(host, pos)` with the block entity's position, as NeoForge's calls `Level.invalidateCapabilities(worldPosition)`: it moves the capability generation there on; every `BlockCapabilityCache` there compares it and looks up again at its next `get`. At the root commit inside a transaction; nothing when it aborts. |
| `applyStructureRotation(mirror, rotation)` | Covered | `r.block_entity_type(..).transform(..)` (`block/block_entity_type.rs`) | The type's transform rewrites its saved data for a structure's `StructureTransform` (mirror and rotation) as templates place it. |

## `IFluidExtension`

Fluid type facts are one record, `FluidTypeProperties` (`crates/horizon-mod-vocab/src/block/fluid_states.rs`), read with
`host.fluid_states().type_properties(key)`. They are static per fluid, not per position or block. The record describes water's and lava's families, and a mod's world
fluid declares its own in the fluid file's `world` object (`crates/horizon-client/src/game/modding/native_block_states.rs`);
any other fluid reads inert values.

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getExplosionResistance(state, level, pos, explosion)` | Covered | `BlockPart::explosion_resistance` on the fluid's block | The part on a fluid's block answers per position and blast (the blast asks it for any cell holding a fluid); water and lava keep their floor of 100, a mod fluid's block is the part's answer. |
| `getFluidType()` | Covered | `host.fluid_states().type_properties` | A mod's world fluid declares light, density, temperature, viscosity, motion scale, fall modifier, the push, swim, drown, extinguish, hydrate and boating answers, its swim and splash sounds and its pathfinding type in its fluid file (`world`); any other fluid reads neutral values. Rarity is not declared. |
| `canConvertToSource(state, level, pos)` | Covered | fluid file `source_conversion`, `FluidPart::fluid_rules` (`FluidRulesEvent.converts_to_source`, `hooks/fluid_rules.rs`), `create_fluid_source` (`hooks/create_fluid_source.rs`) | A mod world fluid declares the rule in its file; its part answers it per position (asked at each flow step), and the global `CreateFluidSourceEvent` still overrides per neighbouring source. |
| `supportsBoating(state, boat)` | Covered | `WorldFluid.supports_boating`, `FluidTypeProperties.supports_boating` | Per fluid: a boat's water scan (status, level, underwater) counts a mod fluid that declares it. |
| `getBlockPathType(state, level, pos, mob, canFloat)` | Covered | `WorldFluid.path_type`, `BlockPart::block_path_type` (`hooks/block_path_type.rs`) | A mod fluid's file names how pathfinding classifies its blocks (`blocked`, `open`, `walkable`, `water`, `lava`, `damaging`, `fire`, `damage_cautious`), used by the node evaluator for both forms; a positional `block_path_type` answer still comes first. The type is static: it is not computed per mob or per `canFloat`. |
| `getAdjacentBlockPathType(state, level, pos, mob, pathType)` | Covered | `BlockPart::adjacent_block_path_type` (`hooks/adjacent_block_path_type.rs`, contract 2) | Asked of the neighbour's block state, with the searching mob (`event.mob`; `None` for a static query such as a mod's supplied path); a mod world fluid answers through its block's part. Test: `native_path_types_tests::a_block_part_gives_the_nodes_beside_its_block_a_path_type`. |
| `canHydrate(state, level, pos, farmland)` | Covered | `WorldFluid.can_hydrate`, `FluidTypeProperties.can_hydrate` | Per fluid, read by farmland's random tick. |
| `canExtinguish(state, level, pos)` | Covered | `WorldFluid.can_extinguish`, `FluidTypeProperties.can_extinguish` | Per fluid, read for burning players, mobs and arrows. |
| `appendHoverText(stack, context, display, lines, flag)` | Covered | `FluidPart::fluid_hover_text` (`hooks/fluid_hover_text.rs`), `fluid_tooltip` (`hooks/fluid_tooltip.rs`) | The fluid's parts add lines after the game's (the name, the amount and, with F3+H, the id) where a fluid slot's tooltip is built; the global `FluidTooltipEvent` then edits the whole list. |

## `BlockItemExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `onBlockPlacedBy(context, level, pos, state, placer, stack)` | Covered | `ItemPart::on_block_placed_by` (`hooks/on_block_placed_by.rs`, hook version 1) | Server notice with a `ServerHost`, the pre-shrink stack, optional player, primary position, final state and placement face/click. Fires once after stack block-entity data and `Block.setPlacedBy` companions exist, before level events and consumption, on player and dispenser block-item placement; a dispenser has no placer. Refused, failed and `entity_place`-canceled placements never notify. An item with no subscribed Part costs one lookup and no stack conversion. |

With `HORIZON_TEST_RESOURCES` pointing to prepared 26.3 resources, the isolated Game regression
places a custom block item, a two-part red bed and a dispenser's shulker box, and checks cancellation
and refusal without consuming the stack:

```sh
cargo test -p horizon-client --lib game::native_hooks::on_block_placed_by_tests::block_items_notify_after_setup_and_before_consumption -- --exact --ignored
```

## `IMenuTypeExtension`

Menu types are content data (`MenuType` in `crates/horizon-mod-package/src/content.rs`, files under
`data/<id>/horizon/menu/`), and the game's own menu engine opens them (`menu::Kind::Mod`). A `MenuPart` can answer
slot rules and whether a player's block menu stays open (`menu_still_valid`, vanilla's `stillValid`), not
construct a menu.

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `create(IContainerFactory)` (static) | Covered | content `MenuType` declaration + `MenuPart::menu_client_open` | The declaration gives the slots, data slots and take-only slots; the client factory's part, reading what the server sent when it opened the menu, is `menu_client_open`. The engine still builds the menu itself. |
| `create(windowId, inventory, buffer)` | Covered | `MenuPart::menu_client_open` (`hooks/menu_client_open.rs`) | Asked on the client as a mod menu opens, before its layout (`menu_screen` or the block's `screen`): the window id, the block position when the menu is of one, and the extra bytes the server gave (`player_open_mod_menu`'s `extra` or `menu_extra_data`, empty when none), which is NeoForge's `FriendlyByteBuf`. A mod keeps what its screen needs; the engine builds the menu from the declaration. |

## `IDispensibleContainerItemExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `emptyContents(entity, level, pos, hitResult, container)` | Covered | `ItemPart::empty_contents` (`hooks/empty_contents.rs`) | Asked on the server for a player's pour once `bucket_empty` let it go on, and for a dispenser before its own placement (`player` and `hit` are `None`). `None` keeps vanilla's emptying; `Some(true)` means the part placed the contents and the stack becomes an empty bucket; `Some(false)` fails. An item with the part reaches the dispenser's bucket behaviour even when it is no mod-fluid bucket, and a server's client does not predict its pour. |

## The other extension interfaces

The sections from here to "Standalone model baking" cover the 54 extension interfaces beyond the 8 gameplay ones
above (`IBaseRailBlockExtension` and `IFallableExtension` have their own tables further down). Many are helpers on vanilla
Java objects (byte buffers, holders, tags, registries, packet listeners, vertex consumers); where a Horizon mod has
an equivalent the row names it, and where the method exists only for data generation or Java internals it is
n/a with the reason. A row with no route is Missing.

## `IBlockEntityRendererExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getRenderBoundingBox(T)` | Covered | `block_entity_render_bounding_box` (`hooks/block_entity_render_bounding_box.rs`) | Client collect hook on the block entity part, asked once a frame per drawn block entity; starts as the block with a margin and may be widened or made infinite. |

## `IClientPacketListenerExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getSessionData()` | Covered | `Host::client_session_set` / `client_session_get` / `client_session_remove` (`host/client_view.rs`) | Bytes keyed by the calling mod's id and a key, held on the client for one connection: cleared on disconnect, on leaving single player and when joining a server. Another mod's values are never visible. A reconfiguration keeps them. |

## `IFontExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `ellipsize(FormattedText, int)` | Covered | `ClientHost::text_ellipsize` (`host/client_text.rs`) | The component whole when it fits the width, else its longest start that fits beside "...", styles kept; measured with the client's active font like `text_width`. |

## `IKeyMappingExtension`

Mod keys are declared with `KeyRegistration` (`client/key_mapping.rs`) and listed through `ClientHost::all_keybinds` (`RegisteredKeyBind`); vanilla mappings are read-only through `ClientHost::mapping`.

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getKey()` | Covered | `RegisteredKeyBind::key` | Current key or mouse button name for any vanilla, Horizon or mod binding. |
| `isActiveAndMatches(InputConstants.Key)` | Covered | `ClientHost::key_active_and_matches(mod_id, id, key)` | The mod mapping is bound to the key or mouse button name and its conflict context and modifiers are active now (a screen open or closed, modifiers held). A vanilla mapping reads `mapping(name).down` only. |
| `setToDefault()` | Covered | `ClientHost::set_keybind(owner, id, default_key, default_modifiers)` | The default is on `RegisteredKeyBind::default_key` and `default_modifiers`; a mod resets by writing them back. |
| `setKeyConflictContext(IKeyConflictContext)` | Covered | `ClientHost::set_key_context(mod_id, id, context)`, `KeyRegistration::context` | Changes a registered mod mapping's context after registration; it is kept across rebinding and shown by `all_keybinds`. Controls' own conflict marks read the registered one. |
| `getKeyConflictContext()` | Covered | `RegisteredKeyBind::context` | `Universal`, `InGame` or `Gui` (`KeyConflictContext`); NeoForge's `IKeyConflictContext` is a closed set here, not an interface mods implement. |
| `getDefaultKeyModifier()` | Covered | `RegisteredKeyBind::default_modifiers` | Shift 1, control 2, alt 4; super is not bound. |
| `getKeyModifier()` | Covered | `RegisteredKeyBind::modifiers` | Same encoding. |
| `setKeyModifierAndCode(KeyModifier, InputConstants.Key)` | Covered | `ClientHost::set_keybind(owner, id, key, modifiers)` | Sets key and modifiers together. |
| `isConflictContextAndModifierActive()` | Covered | `ClientHost::key_active(mod_id, id)` | The game's own "active now" answer for a mod mapping: its context's screens are showing and every modifier its binding holds is down. |
| `hasKeyModifierConflict(KeyMapping)` | Covered | `RegisteredKeyBind::has_key_modifier_conflict(&other)` | Contexts overlap and one mapping's modifier set holds the other's key; compare two `all_keybinds` rows. |
| `getDisplayName()` | Covered | `RegisteredKeyBind::label` | Already translated; a vanilla mapping gives the held key through `KeyMapping::label`. |

## `IMinecraftExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getLocale()` | Covered | `Host::client_language()` (`host/services.rs`) | Returns the language code string (`en_us`), not a Java `Locale`. |

## `IModelProviderExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `modLocation(String)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `mcLocation(String)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |

## `IRenderStateExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getRenderData(ContextKey<T>)` | Covered | `RenderKey<T>`, `RenderData::get_key` | A typed key object carries the value type, so a mod reads and writes `T` without a string at each call: `const GLOW: RenderKey<f32> = RenderKey::new("mymod:glow")`, then `data.get_key(GLOW, ..)`. `T` is any `RenderDataType` (`bool`, `i32`, `u32`, `i64`, `f32`, `f64`, `String`), the values a render-state slot can hold across wasm; a Java object has no such form. The string-keyed `RenderData::get` stays. Mods fill the slots in `extract_level_render_state` and `extract_entity_render_state` and read them in the same frame's mob, entity renderer and entity layer draws; vanilla render states of things no mod hook draws carry none. |
| `setRenderData(ContextKey<T>, T)` | Covered | `RenderKey<T>`, `RenderData::set_key` | A typed key object carries the value type, so a mod reads and writes `T` without a string at each call: `const GLOW: RenderKey<f32> = RenderKey::new("mymod:glow")`, then `data.set_key(GLOW, ..)`. `T` is any `RenderDataType` (`bool`, `i32`, `u32`, `i64`, `f32`, `f64`, `String`), the values a render-state slot can hold across wasm; a Java object has no such form. The string-keyed `RenderData::set` stays. Mods fill the slots in `extract_level_render_state` and `extract_entity_render_state` and read them in the same frame's mob, entity renderer and entity layer draws; vanilla render states of things no mod hook draws carry none. |
| `getRenderDataOrThrow(ContextKey<T>)` | Covered | `RenderKey<T>`, `RenderData::get_key_or_throw` | A typed key object carries the value type, so a mod reads and writes `T` without a string at each call: `const GLOW: RenderKey<f32> = RenderKey::new("mymod:glow")`, then `data.get_key_or_throw(GLOW, ..)`. `T` is any `RenderDataType` (`bool`, `i32`, `u32`, `i64`, `f32`, `f64`, `String`), the values a render-state slot can hold across wasm; a Java object has no such form. The string-keyed `RenderData::get_or_throw` stays. Mods fill the slots in `extract_level_render_state` and `extract_entity_render_state` and read them in the same frame's mob, entity renderer and entity layer draws; vanilla render states of things no mod hook draws carry none. |
| `getRenderDataOrDefault(ContextKey<T>, T)` | Covered | `RenderKey<T>`, `RenderData::get_key_or` | A typed key object carries the value type, so a mod reads and writes `T` without a string at each call: `const GLOW: RenderKey<f32> = RenderKey::new("mymod:glow")`, then `data.get_key_or(GLOW, ..)`. `T` is any `RenderDataType` (`bool`, `i32`, `u32`, `i64`, `f32`, `f64`, `String`), the values a render-state slot can hold across wasm; a Java object has no such form. The string-keyed `RenderData::get_or` stays. Mods fill the slots in `extract_level_render_state` and `extract_entity_render_state` and read them in the same frame's mob, entity renderer and entity layer draws; vanilla render states of things no mod hook draws carry none. |

## `ITexturedModelExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `updateTemplate(UnaryOperator<ModelTemplate>)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |

## `IVertexConsumerExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `misc(VertexFormatElement, int...)` | n/a | — | Horizon mods submit geometry through `WorldDrawContext`, baked quads and `DrawContext`, never a Java `VertexConsumer`; vertex layout and normals are the renderer's. |
| `putMutableQuad(PoseStack.Pose, MutableQuad, QuadInstance)` | n/a | — | Same: no vertex-consumer surface. |
| `applyBakedNormals(Vector3f, BakedNormals, int, Matrix3f)` | n/a | — | Same: no vertex-consumer surface. |

## `ItemModelGeneratorsExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `generateDynamicTrimmableArmorSet(Item, Item, Item, Item, TrimmedArmorModel.PaletteTransform)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `generateDynamicTrimmableArmorSet(Item, Item, Item, Item, int, TrimmedArmorModel.PaletteTransform)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `generateDynamicTrimmableItem(Item, Identifier, TrimmedArmorModel.PaletteTransform)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `generateDynamicTrimmableItem(Item, Identifier, int, TrimmedArmorModel.PaletteTransform)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `generateDynamicTrimmableItem(Item, Identifier, Identifier, TrimmedArmorModel.PaletteTransform)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `generateDynamicTrimmableItem(Item, Identifier, Identifier, int, TrimmedArmorModel.PaletteTransform)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |

## `IClientBlockExtensions`

Routes follow `docs/modding/src/reference/neoforge-events.md` (`RegisterClientExtensionsEvent`: `Registrar::register_client_extensions`).

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `addHitEffects(BlockState, Level, BlockPos, Direction, ParticleEngine)` | Covered | `BlockPart::add_hit_effects` (`hooks/add_hit_effects.rs`) | Mining particles. |
| `addDestroyEffects(BlockState, Level, BlockPos, ParticleEngine)` | Covered | `BlockPart::add_destroy_effects` | Break particles. |
| `playHitSound(BlockState, Level, BlockPos, Direction, SoundManager)` | Covered | `BlockPart::play_hit_sound` (`hooks/play_hit_sound.rs`) | Returning `Flow::Cancel` handles the hit and suppresses the default. |
| `playBreakSound(BlockState, Level, BlockPos)` | Covered | `BlockPart::play_break_sound` (`hooks/play_break_sound.rs`) | Same shape. |
| `getFogColor(BlockState, LevelReader, BlockPos, Entity, Vector3d, float)` | Covered | `BlockPart::block_fog_color` (`hooks/block_fog_color.rs`) | Asked of the parts of the block at the camera, with the state, its position, the camera entity's id, the partial tick and the fog RGB vanilla computed; runs before the global `compute_fog_color` listeners. The level is read through the host. |
| `collectDynamicTintValues(BlockState, BlockAndTintGetter, BlockPos, IntList)` | Covered | `BlockPart::block_dynamic_tint_values` (`hooks/block_dynamic_tint_values.rs`, native and wasm) and `BlockTintSource::collect_dynamic_tint_values` (`block/block_tint.rs`, native) | Two routes. A part pushes the colours by tint index on the client thread at the tick-end pass (positions that requested an update, and blocks whose part answers it, when written or loaded); they are stored per position, captured by the mesh job and applied by the mesher as the worker callback's are: a face with tint index `i` takes `values[i]`, else the source's `color_in_world`, and the client list wins for an index it covers. The native worker callback (gated by `uses_dynamic_tint_values`, with `level.model_data(pos)` readable) stays and is refused for wasm. The values are baked into the vertices, so a change is a remesh (the stored list changing dirties the section), not a recolour. |

## `IClientFluidTypeExtensions`

A fluid's still sprite and tint are in its fluid file; flowing and overlay sprites are `register_fluid_models`.

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getRenderOverlayTexture(Minecraft)` | Covered | fluid file `screen_overlay` (`FluidLook::screen_overlay`) | The atlas sprite drawn over the view in place of `misc/underwater` while the camera is inside the mod's world fluid; a sprite the atlas lacks keeps water's. |
| `extractOverlay(Minecraft, LocalPlayer, PlayerRenderState, BlockPos, float)` | Covered | `extract_block_screen_effect` (`Water`), `block_screen_effect_draw` | A fluid names its overlay texture in `screen_overlay`; drawing something else is done by code through the global `Water` hooks (`extract_block_screen_effect`, `block_screen_effect_draw`), filtered by the state the camera is in, so a mod draws the overlay for its own fluid at the moment NeoForge asks. The hook is global rather than asked of the fluid, and is handed Horizon's draw context in place of `Minecraft`, `LocalPlayer` and the player's render state. |
| `modifyFogColor(Camera, float, ClientLevel, int, float, Vector4f)` | Covered | `FluidPart::fluid_fog_color` (`hooks/fluid_fog_color.rs`), `compute_fog_color` (`hooks/compute_fog_color.rs`) | The part is asked only while the camera is in its fluid, after `block_fog_color` and before the global listener (filtered with `camera_submersion`). |
| `modifyFogRender(Camera, FogEnvironment, float, float, FogData)` | Covered | `FluidPart::fluid_render_fog` (`hooks/fluid_render_fog.rs`), `render_fog` (`hooks/render_fog.rs`) | The part is asked only while the camera is in its fluid, before the global listener on the final fog (colour and distances). |

## `IClientItemExtensions`

Routes follow `docs/modding/src/reference/neoforge-events.md` and the Client section of `docs/neoforge-parity.md`.

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getFont(ItemStack, IClientItemExtensions.FontContext)` | Covered | `ItemPart::item_font` (`hooks/item_font.rs`) | Asked per stack for `item_count` (the count over every icon) and `tooltip` (the name line, unless the name sets its own font); the answer is a font id. The hotbar's selected-item name takes its font through `highlight_tip`'s text. |
| `getArmPose(LivingEntity, InteractionHand, ItemStack)` | Covered | `get_arm_pose` (`hooks/get_arm_pose.rs`), `arm_pose_transform` | Replaces the humanoid pose for local and remote players and humanoid mobs; custom poses register through `ArmPosesRegistrar`. |
| `applyForgeHandTransform(PoseStack, PlayerRenderState, HumanoidArm, ItemStack, float, float, float)` | Covered | `ItemPart::apply_hand_transform` (`hooks/apply_hand_transform.rs`) | Asked of the parts of the held item as its first-person pose is built, with the hand, swing and equip progress; the part adds a translation, rotation and scale in the hands' view space and sets `replace_vanilla` to skip vanilla's equip, swing and use pose, as NeoForge's `true` does. Maps and the empty arm go through `render_hand`. |
| `getHumanoidArmorModel(ItemStack, EquipmentClientInfo.LayerType, Model)` | Covered | `armor_model_submit` (`hooks/armor_model_submit.rs`) | An item part draws a worn piece's model itself (geometry through the draw context, posed on the wearer's humanoid parts) in place of the equipment-asset layer; there is no vanilla `Model` object to replace. The world, the inventory's player box, the mount menu and `DrawContext::entity` previews run it; the smithing screen's armour stand, which is not a mob, still does not. |
| `getGenericArmorModel(ItemStack, EquipmentClientInfo.LayerType, Model)` | Covered | `armor_model_submit` | Same hook; a mob's worn armour is drawn through it as a player's is, in previews too. |
| `setupModelAnimations(LivingEntity, ItemStack, EquipmentSlot, Model, float, float, float, float, float, float)` | Covered | `armor_model_submit` | The hook is handed the wearer's render state and its humanoid parts as vanilla posed them this frame, in the world and in previews; the part attaches its own geometry to them, there is no model to animate. |
| `renderFirstPersonOverlay(ItemStack, EquipmentSlot, Player, GuiGraphicsExtractor, DeltaTracker)` | Covered | `first_person_overlay` (`hooks/first_person_overlay.rs`) | What a worn or held item shows over the first-person view. |
| `shouldBobAsEntity(ItemStack)` | Covered | `should_bob_as_entity` (`hooks/should_bob_as_entity.rs`) | — |
| `shouldSpreadAsEntity(ItemStack)` | Covered | `should_spread_as_entity` (`hooks/should_spread_as_entity.rs`) | — |
| `getArmorLayerTintColor(ItemStack, EquipmentClientInfo.Layer, int, int)` | Covered | `armor_layer_tint` (`hooks/armor_layer_tint.rs`) | Layer colour and the default dye colour share one hook. |
| `getDefaultDyeColor(ItemStack)` | Covered | `armor_layer_tint` | Same hook as the layer tint. |
| `getArmorTexture(ItemStack, EquipmentClientInfo.LayerType, EquipmentClientInfo.Layer, Identifier)` | Covered | `armor_layer_texture` (`hooks/armor_layer_texture.rs`) | — |
| `getScopeOverlayTexture(ItemStack)` | Covered | `scope_overlay_texture` (`hooks/scope_overlay_texture.rs`) | An item scopes when its use animation is the spyglass's. |

## `IClientMobEffectExtensions`

Visibility is effect-file data; the drawing is code.

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `isVisibleInInventory(MobEffectInstance)` | Covered | mob effect file `MobEffect::hidden_in_inventory` | Static per effect, not per instance. |
| `isVisibleInGui(MobEffectInstance)` | Covered | mob effect file `MobEffect::hidden_in_hud` | Static per effect, not per instance. |
| `extractInventoryIcon(MobEffectInstance, AbstractContainerScreen<?>, GuiGraphicsExtractor, int, int, int, int, int)` | Covered | `MobEffectPart::mob_effect_inventory_icon` (`hooks/mob_effect_inventory_icon.rs`), `effect_inventory_icon` (`hooks/effect_inventory_icon.rs`) | The part is asked for its effect only, before the global hook. |
| `extractInventoryText(MobEffectInstance, AbstractContainerScreen<?>, GuiGraphicsExtractor, int, int, int, int)` | Covered | `MobEffectPart::mob_effect_inventory_text` (`hooks/mob_effect_inventory_text.rs`), `effect_inventory_text` (`hooks/effect_inventory_text.rs`) | The part is asked for its effect only, before the global hook. |
| `extractHudIcon(MobEffectInstance, Hud, GuiGraphicsExtractor, int, int, int, int, int)` | Covered | `MobEffectPart::mob_effect_hud_icon` (`hooks/mob_effect_hud_icon.rs`), `effect_hud_icon` (`hooks/effect_hud_icon.rs`) | The part is asked for its effect only, before the global hook. |

## `IAbstractBoatExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `canBoatInFluid(FluidState)` | Covered | `EntityPart::can_boat_in_fluid` (`hooks/can_boat_in_fluid.rs`), `WorldFluid.supports_boating` | The boat type's parts are asked for each fluid block its water scan meets (`fluid` is the fluid's id; `can_boat` arrives as the fluid's own answer), so one boat type can float on lava or ignore water. Source or flowing form is not told. |
| `canBoatInFluid(FluidType)` | Covered | `EntityPart::can_boat_in_fluid` (`hooks/can_boat_in_fluid.rs`), `FluidTypeProperties.supports_boating` | Same part method, keyed by the fluid's id. |

## `IAdvancementBuilderExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `save(BootstrapContext<Advancement>, Identifier)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `save(BootstrapContext<Advancement>, Identifier, ICondition...)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |

## `IAttributeExtension`

Attributes are declared with `declare_entity_attributes`; tooltip lines for modifiers are edited by global hooks.

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `toValueComponent(AttributeModifier.Operation, double, TooltipFlag)` | Covered | `attribute_modifier_format` (`hooks/attribute_modifier_format.rs`) | The hook is asked with the attribute, modifier, amount, operation and advanced flag; `line` replaces the ordinary line, built from the amount as the mod likes. The declared `display` kinds stay the default. |
| `toComponent(AttributeModifier, TooltipFlag)` | Covered | `attribute_modifier_format` (`hooks/attribute_modifier_format.rs`) | `line` replaces the whole line of a modifier; `add_attribute_tooltips` and `gather_skipped_attribute_tooltips` still add and skip lines. |
| `getDebugInfo(AttributeModifier, TooltipFlag)` | Covered | `attribute_modifier_format` (`hooks/attribute_modifier_format.rs`) | `debug` replaces the line an advanced tooltip shows under the modifier line (any attribute, once a mod sets it). |
| `getBaseId()` | Covered | `AttributeTooltip::base_modifier` | The namespaced id of the attribute's base modifier, set at `declare_attribute`. |
| `toBaseComponent(double, double, boolean, TooltipFlag)` | Covered | `attribute_modifier_format` (`hooks/attribute_modifier_format.rs`) | `base_line` replaces the base modifier's total line; the engine indents it and colours it green. |
| `getMergedStyle(boolean)` | Covered | `attribute_modifier_format` (`hooks/attribute_modifier_format.rs`) | `color` replaces the line's colour (`rgba`); the declared sentiment is the default. |

## `IBlockGetterExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getAuxLightManager(BlockPos)` | Covered | `BlockEntityPart::block_aux_light` (`hooks/block_aux_light.rs`) | Not a manager object: a mod block entity answers its extra block light (0 to 15) at the tick's end, and the client's light engine emits the larger of it and the state's own light at the cell (`Chunk::aux_emission`, seeded by the full light job and kept by relights), so walls stop it as for any block light, and the mesher, client brightness reads and `LevelRef::brightness` on this client see it. Client side only: not saved, not sent, so a server's spawn checks do not see it (the hook is client-side by declaration). |
| `getAuxLightManager(ChunkPos)` | Covered | `BlockEntityPart::block_aux_light` | Same: a chunk's aux lights are those of its block entities, held in the chunk (`Chunk::aux_emission`). |
| `getModelData(BlockPos)` | Covered | `BlockAndTintGetter::model_data` (`block/block_tint.rs`) | Read on the mesh worker, by a tint source or section geometry, from the snapshot the job captured at dispatch, as entries by property id; the client's own read elsewhere is `Host::level_model_data`. A block getter that is not the client's level (a server level, a `LevelHost`) has no model data, as the interface's own default in NeoForge returns empty data away from the client level. |

## `IBucketPickupExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getPickupSound(BlockState)` | Covered | `BlockPart::bucket_pickup_sound` (`hooks/bucket_pickup_sound.rs`), `host.tags().fluid_pickup_sound(fluid)` | Asked of the block part a player's empty bucket collected from (a fluid source, a waterlogged block, a bubble column), with the state before the pickup and the sound vanilla plays (the fluid's declared one); the part sets another sound event. A dispenser and the fluid host calls keep the fluid's sound. |

## `IClientCommonPacketListenerExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `send(CustomPacketPayload)` | Covered | `send_payload_to_server` (`host/payloads.rs`), typed `ToServer` payloads | Both configuration and play; queued, not acknowledged. |
| `disconnect(Component)` | Covered | `ClientHost::disconnect(reason)` (`host/network.rs`) | Takes effect at the end of the frame. |

## `ICommandSourceExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getGameProfile()` | Covered | `Host::player_profile(player)` for `CommandSource::Player` | Console, command blocks and functions have no profile, as NeoForge's empty `Optional`. |

## `ICommandSourceStackExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getScoreboard()` | Covered | `host/scoreboard.rs` (`team`, scores) | The server's scoreboard is a host area, not a property of the command source. |
| `getAdvancement(Identifier)` | Covered | `ServerHost::advancement(id)` (`host/advancements.rs`) | — |
| `getUnsidedLevel()` | n/a | — | A `LevelRef` handle is the level on either side; there is no sided/unsided level to unwrap. |
| `getSourceProfile()` | Covered | `CommandSource::Player` then `player_profile` | Same as the profile row. |

## `IDataComponentHolderExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `addToTooltip(DataComponentType<T>, Item.TooltipContext, TooltipDisplay, Consumer<Component>, TooltipFlag)` | Covered | `ItemResource::component_tooltip` (`item_resource_component_tooltip`) | Client host method: the lines the engine's own provider for a data component adds to a stack's tooltip (empty when the stack lacks or hides it, none for a component the builder lists no details for), to append where a mod builds its own tooltip. The registered appenders and item parts are not asked, so it never recurses. `register_tooltip_appender` still adds a component's lines to ordinary tooltips. |
| `addToTooltip(Supplier<? extends DataComponentType<T>>, Item.TooltipContext, TooltipDisplay, Consumer<Component>, TooltipFlag)` | Covered | `ItemResource::component_tooltip` (`item_resource_component_tooltip`) | Client host method: the lines the engine's own provider for a data component adds to a stack's tooltip (empty when the stack lacks or hides it, none for a component the builder lists no details for), to append where a mod builds its own tooltip. The registered appenders and item parts are not asked, so it never recurses. `register_tooltip_appender` still adds a component's lines to ordinary tooltips. |

## `IDataComponentMapBuilderExtensions`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `set(Supplier<? extends DataComponentType<T>>, T)` | n/a | — | Supplier-unwrapping overload of a Java builder. Item components are content data (`components` patch) or `modify_default_components`. |

## `IEnchantmentExtension`

NeoForge 26.3 declares no public method on this interface.

## `IFluidStateExtension`

The fluid-state receiver of the `IFluidExtension` methods (all but `appendHoverText`): the verdicts are the same.

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getExplosionResistance(BlockGetter, BlockPos, Explosion)` | Covered | `BlockPart::explosion_resistance` on the fluid's block | As the row above: asked per position and blast; the fluid file's value is the fallback. |
| `getFluidType()` | Covered | `host.fluid_states().type_properties` | As `IFluidExtension.getFluidType`. |
| `canConvertToSource(ServerLevel, BlockPos)` | Covered | fluid file `source_conversion`, `FluidPart::fluid_rules` | As `IFluidExtension.canConvertToSource`. |
| `supportsBoating(AbstractBoat)` | Covered | `WorldFluid.supports_boating` | As `IFluidExtension.supportsBoating`. |
| `getBlockPathType(BlockGetter, BlockPos, Mob, boolean)` | Covered | `WorldFluid.path_type` | As `IFluidExtension.getBlockPathType`. |
| `getAdjacentBlockPathType(BlockGetter, BlockPos, Mob, PathType)` | Covered | `BlockPart::adjacent_block_path_type` | As `IFluidExtension.getAdjacentBlockPathType`, including the mob. |
| `canHydrate(BlockGetter, BlockState, BlockPos)` | Covered | `WorldFluid.can_hydrate` | As `IFluidExtension.canHydrate`. |
| `canExtinguish(BlockGetter, BlockPos)` | Covered | `WorldFluid.can_extinguish` | As `IFluidExtension.canExtinguish`. |

## `IFriendlyByteBufExtension`

Horizon has no `FriendlyByteBuf`: a payload is a typed `PayloadCodec` value written and read through `PayloadWriter` and `PayloadReader` (`content/payload_codec.rs`), with bounded lengths.

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `readArray(IntFunction<T[]>, StreamDecoder<? super FriendlyByteBuf, T>)` | Covered | `PayloadReader::list(limit, read)` | Length-prefixed, capped by a limit. |
| `writeArray(T[], StreamEncoder<? super FriendlyByteBuf, T>)` | Covered | `PayloadWriter::list(items, limit, write)` | — |
| `writeByte(byte)` | Covered | `PayloadWriter::u8`, `PayloadWriter::i8` | Bytes are one of the fixed-width writers. |
| `readMap(StreamDecoder<? super FriendlyByteBuf, K>, BiFunction<FriendlyByteBuf, K, V>)` | Covered | `PayloadReader::map(limit, key, value)` | A bounded list of key then value entries, in written order. |
| `writeMap(Map<K, V>, StreamEncoder<? super FriendlyByteBuf, K>, TriConsumer<FriendlyByteBuf, K, V>)` | Covered | `PayloadWriter::map(entries, limit, key, value)` | Same wire form. |

## `IHolderExtension`

A registry entry is a named value, `RegistryEntry { registry, id }`, or a typed key (`BlockKey`, `ItemKey`...); there is no `Holder` indirection.

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getDelegate()` | n/a | — | Java holder indirection (a reference holder inside a wrapper); a key already names the entry. |
| `unwrapLookup()` | n/a | — | Holder-to-lookup unwrapping; reads go through `Host::registry_entry` and `registry_entries`. |
| `getKey()` | Covered | `RegistryEntry::id`, `key.id(host)` | — |
| `key()` | Covered | `RegistryEntry::id`, `key.id(host)` | — |
| `keyOrNull()` | Covered | `RegistryEntry::id`, `key.id(host)` | A name has no holder to be unbound, so the "or null" case is `registry_entry` returning `None`. |

## `IHolderLookupProviderExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `holderOrThrow(ResourceKey<T>)` | Covered | `Host::registry_entry(registry, id)` (`host/keys.rs`) | `None` for an unknown entry, where NeoForge throws. |
| `holder(ResourceKey<T>)` | Covered | `Host::registry_entry(registry, id)` | — |

## `IHolderSetExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `addInvalidationListener(Runnable)` | Covered | `tags_changed` (`hooks/tags_changed.rs`), `tags_updated` | The hook is told, once for each of `minecraft:block`, `item` and `fluid` whose tag table changed, the sorted ids of the tags added, removed or edited since this side's last announcement, right before `tags_updated`, so a mod drops the caches of those tags only. Each side (server data load, client packet) is diffed against its own last tables; nothing is diffed while no mod listens. There is no per-`HolderSet` object to attach a listener to: the mod filters on the tag ids it cached. |
| `serializationType()` | n/a | — | Serialization form of a Java holder set; tags are data files and `registry_entry_in_tag` reads membership. |
| `isImmediatelyResolvable()` | n/a | — | Same: no holder sets. |

## `IItemPropertiesExtensions`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `component(Supplier<? extends DataComponentType<T>>, T)` | Covered | content item `Item::components` patch (`crates/horizon-mod-package/src/content.rs`) | Item components are content data over a vanilla template. |

## `IItemStackExtension`

Receiver is the stack. Most methods are the `IItemExtension` rows; the verdicts repeat theirs (see `IItemExtension`).

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `onItemUseFirst(UseOnContext)` | Covered | `ItemPart::on_item_use_first` | — |
| `shouldCauseBlockBreakReset(ItemStack)` | Covered | `ItemPart::should_cause_block_break_reset` | — |
| `isPrimaryItemFor(Holder<Enchantment>)` | Covered | `ItemPart::is_primary_item_for` | — |
| `supportsEnchantment(Holder<Enchantment>)` | Covered | `ItemPart::supports_enchantment` | Per item and enchantment, resolved when parts install. |
| `getAllEnchantments(HolderLookup.RegistryLookup<Enchantment>)` | Covered | `get_enchantment_level` with no target | — |
| `getEquipmentSlot()` | Covered | `ItemResource::equippable_slot` | — |
| `onEntitySwing(LivingEntity, InteractionHand)` | Covered | `ItemPart::on_entity_swing` | — |
| `onStopUsing(LivingEntity, int)` | Covered | `ItemPart::on_stop_using` | — |
| `getEntityLifespan(Level)` | Covered | `ItemPart::item_lifespan` | Per-entity despawn age. |
| `onEntityItemUpdate(ItemEntity)` | Covered | `ItemPart::on_entity_item_update` | — |
| `getXpRepairRatio()` | Covered | `ItemPart::xp_repair_ratio` | — |
| `onAnimalArmorTick(Level, Mob)` | Covered | `ItemPart::animal_armor_tick` | — |
| `canEquip(EquipmentSlot, LivingEntity)` | Covered | `ItemPart::can_equip` | — |
| `onDroppedByPlayer(Player)` | Covered | `ItemPart::on_dropped_by_player` | — |
| `getHighlightTip(Component)` | Covered | `ItemPart::highlight_tip` | — |
| `doesSneakBypassUse(LevelReader, BlockPos, Player)` | Covered | `ItemPart::does_sneak_bypass_use` | — |
| `isCombineRepairable()` | Covered | `ItemPart::is_combine_repairable` | — |
| `isPiglinCurrency()` | Covered | `ItemPart::is_piglin_currency` | — |
| `makesPiglinsNeutral(LivingEntity)` | Covered | `ItemPart::makes_piglins_neutral` | — |
| `isGazeDisguise(Player, LivingEntity)` | Covered | `ItemPart::is_gaze_disguise` | Per-item answer. |
| `canWalkOnPowderedSnow(LivingEntity)` | Covered | `ItemPart::can_walk_on_powdered_snow` | Players per stack; mobs per item. |
| `getSweepHitBox(Player, Entity)` | Covered | `ItemPart::sweep_hit_box` | — |
| `onDestroyed(ItemEntity, DamageSource)` | Covered | `ItemPart::item_destroyed` | The stack, the damage type and the item entity's id. |
| `isNotReplaceableByPickAction(Player, int)` | Covered | `ItemPart::is_not_replaceable_by_pick_action` | — |
| `canGrindstoneRepair()` | Covered | `ItemPart::can_grindstone_repair` | — |
| `getCapability(ItemCapability<T, C>, C)` | Covered | `ItemPlace::capability(host, &ITEM_ITEMS)` (`concepts/capabilities/item-places-and-components.md`) | Item capabilities register with `Registrar::item_capability`. |
| `getCapability(ItemCapability<T, Void>)` | Covered | `ItemPlace::capability(host, &ITEM_ITEMS)` | Void-context overload. |
| `getAttributeModifiers()` | Covered | `ItemPart::default_attribute_modifiers`, `item_attribute_modifier` | See `getDefaultAttributeModifiers`. |
| `canFitInsideContainerItems()` | Covered | `ItemPart::can_fit_inside_container_items` | — |
| `onGlideDamage(LivingEntity, EquipmentSlot)` | Covered | `ItemPart::glide_damage` | — |

## `ILevelExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getMaxEntityRadius()` | n/a | — | The padding vanilla's entity lookup adds around a query box. Horizon mods do not see the lookup's internals; a mod entity's box is declared as data or answered by `entity_size`. Not verified against Horizon's entity index. |
| `increaseMaxEntityRadius(double)` | n/a | — | Same. |
| `getModelDataManager()` | Covered | `Host::level_model_data` and `Host::request_model_data_update` (`host/client_render.rs`) | The manager's `getAt(pos)` and `requestRefresh(pos)` as two client host calls: a mod reads a position's data and asks for its refresh at the same moments through the same two operations; only the object that groups them is absent. A position with no mod block entity has data when a block part answers `block_state_model_data` there. |
| `getSessionData()` | Covered | `AttachmentType` with no codec on `AttachmentHolder::Level` | Server side: a codec-less level attachment is never saved or synced and lives with the open world, so it serves a server level's session data. The client's connection data is `client_session_set` and its siblings, so a mod keeps session data on either side; the two halves are two calls because a server level and a client level share no object. |
| `getCapability(BlockCapability<T, C>, BlockPos, C)` | Covered | `LevelRef::capability(host, &KEY, pos, side)` | Registered with `block_capability` / `block_entity_capability`. |
| `getCapability(BlockCapability<T, C>, BlockPos, BlockState, BlockEntity, C)` | Covered | `LevelRef::capability` | The overload with a known state and block entity is a lookup by position. |
| `getCapability(BlockCapability<T, Void>, BlockPos)` | Covered | `LevelRef::capability` | Void-context overload (`side` `None`). |
| `getCapability(BlockCapability<T, Void>, BlockPos, BlockState, BlockEntity)` | Covered | `LevelRef::capability` | Same. |
| `invalidateCapabilities(BlockPos)` | Covered | `LevelRef::invalidate_capabilities(host, pos)` | Moves the position's generation; takes effect at transaction commit. |
| `invalidateCapabilities(ChunkPos)` | Covered | `LevelRef::invalidate_chunk_capabilities(host, [chunk_x, chunk_z])` | Every position of the chunk reads a new generation at the root commit (an aborted transaction changes nothing); the level's other kept capabilities look again once. Test: `native_capability_cache_tests::invalidating_a_chunk_makes_every_position_in_it_ask_again`. |
| `getDescriptionKey()` | Covered | `LevelRef::description_key(host)` | `dimension.<namespace>.<path>` of the dimension id; a mod dimension ships that key in its language file. |
| `getDescription()` | Covered | `LevelRef::description(host)` | The key translated, or the key itself when no language file has it (a string, not a component). |

## `ILevelReaderExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `isAreaLoaded(BlockPos, int)` | Covered | `LevelRef::is_area_loaded(host, center, radius)` | Every chunk the box touches is loaded; false when the box is wholly outside the level's height. |
| `holderOrThrow(ResourceKey<T>)` | Covered | `Host::registry_entry` | — |
| `holder(ResourceKey<T>)` | Covered | `Host::registry_entry` | — |

## `IMenuProviderExtension`

Mod menus are content data opened by `player_open_mod_menu` (see `IMenuTypeExtension`).

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `shouldTriggerClientSideContainerClosingOnOpen()` | Covered | `MenuReplace` argument of `player_open_mod_menu` | Chooses whether the client is first sent a close for the old screen. |
| `writeClientSideData(ServerPlayer, AbstractContainerMenu, RegistryFriendlyByteBuf)` | Covered | `player_open_mod_menu(.., extra, ..)`, `menu_extra_data` (`hooks/menu_extra_data.rs`) | Up to 32 KiB of bytes the screen reads with `screen_extra_data`; the block-opened path asks the hook. |
| `writeClientSideData(AbstractContainerMenu, RegistryFriendlyByteBuf)` | Covered | `player_open_mod_menu(.., extra, ..)` | Same bytes, without a player argument. |

## `IMinecraftServerExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getSessionData()` | Covered | `AttachmentType` with no codec on `AttachmentHolder::Level` | A codec-less level attachment is never saved or synced and lives with the open world: the server's session data. |

## `IMobEffectExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `getSortOrder(MobEffectInstance)` | Covered | `effect_sort_order` (`hooks/effect_sort_order.rs`), mob effect content `sort_order` (`crates/horizon-mod-package/src/content.rs`) | A client hook asked each frame the HUD or the inventory lists an effect, with the instance (id, amplifier, duration, ambient) and the effect's own value (its colour, or a content mod's `sort_order`); the answer sorts where vanilla compares the colour. A global hook, not a method on the effect. |

## `IPacketFlowExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `isClientbound()` | n/a | — | Payload handlers are declared per direction (`ToClient`, `ToServer`, `Both`), so a handler never asks which way a packet flows. |
| `isServerbound()` | n/a | — | Same. |
| `getReceptionSide()` | n/a | — | Same: the side is the handler's declaration. |

## `IPlayerExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `isCloseEnough(Entity, double)` | Covered | `player_within_entity_reach(player, entity, EntityReach)` | Both sides (local player only on a client). |
| `openMenu(MenuProvider, BlockPos)` | Covered | `player_open_mod_menu` (`host/players.rs`), `player_open_menu` | Opens mod menu types and block entity menus; a vanilla menu has no provider a mod can build. |
| `openMenu(MenuProvider, Consumer<RegistryFriendlyByteBuf>)` | Covered | `player_open_mod_menu`, `menu_extra_data` | The extra-data writer is the `extra` bytes. |
| `mayFly()` | Covered | `player_may_fly(player)` | Both sides. |
| `isFakePlayer()` | Covered | `player_is_fake(player)` | — |

## `IPlayerListExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `broadcastAll(CustomPacketPayload)` | Covered | typed `Payload::send_to_all` | — |
| `broadcastAll(CustomPacketPayload, ResourceKey<Level>)` | Covered | typed `Payload::send_in_level` | — |
| `broadcast(double, double, double, double, ResourceKey<Level>, CustomPacketPayload)` | Covered | typed `Payload::send_near` | Position, radius and level. |
| `broadcast(Player, double, double, double, double, ResourceKey<Level>, CustomPacketPayload)` | Covered | typed `Payload::send_near` with `exclude` | — |

## `IRecipeOutputExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `accept(ResourceKey<Recipe<?>>, Recipe<?>, AdvancementHolder, ICondition...)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `withConditions(ICondition...)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `withContext(UnaryOperator<RecipeContextBuilder>)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |

## `IServerChunkCacheExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `sendToTrackingPlayersAndSelf(Entity, CustomPacketPayload)` | Covered | typed `Payload::send_tracking_entity_and_self` | Sends to every player tracking the entity and to the entity itself when it is a player, in one host call; `send_tracking_entity` keeps the trackers alone. |
| `sendToTrackingPlayers(Entity, CustomPacketPayload)` | Covered | typed `Payload::send_tracking_entity` | — |

## `IServerCommonPacketListenerExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `send(CustomPacketPayload)` | Covered | `PlayerRef::send_payload`, typed `Payload::send` | Queued at root commit. |
| `send(Packet<?>, ChannelFutureListener)` | Covered | `Host::player_send_packet(player, ClientboundPlayPacket)` (`host/network.rs`) | Sends a named vanilla clientbound play packet as is; no listener. |
| `send(CustomPacketPayload, ChannelFutureListener)` | Covered | `PlayerRef::send_payload_tracked`, `PlayerRef::payload_send_status` | Returns a `PayloadSendHandle`; its status reads `Pending`, then `Written` once the connection's writer has put every byte of the frame on the connection (NeoForge's listener moment, not a client acknowledgement) or `Failed` when the transaction rolled back or the connection closed first. A poll on the game thread rather than a callback, so native and wasm mods read it alike; a finished status is forgotten once read. |

## `IServerConfigurationPacketListenerExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `finishCurrentTask(ConfigurationTask.Type)` | Covered | `ConfigurationTaskContext::finish`, `IPayloadContext::finish_configuration_task` | For tasks registered with `register_configuration_task`. |

## `IServerGamePacketListenerExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `sendBundled(CustomPacketPayload...)` | Covered | `PlayerRef::send_payloads_bundled` | The payloads go between two bundle delimiters in one root commit: a Horizon client applies them in the same tick, a vanilla client gets vanilla's delimiters. All are checked first, so one refusal sends none; more than 4096 is `Backpressure`. |
| `sendBundled(Iterable<CustomPacketPayload>)` | Covered | `PlayerRef::send_payloads_bundled` | Same. |

## `ITagAppenderExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `addTags(TagKey<T>...)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `addOptionalTags(TagKey<T>...)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `add(TagEntry)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `replace()` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `replace(boolean)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `remove(ResourceKey<T>)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `remove(ResourceKey<T>, ResourceKey<T>...)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `remove(TagKey<T>)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `remove(TagKey<T>, TagKey<T>...)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |

## `ITagBuilderExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `removeElement(Identifier)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |
| `removeTag(Identifier)` | n/a | — | Data generation helper: a Horizon mod ships its data files (JSON, content data) directly and has no generator step. |

## `ITransformationExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `isIdentity()` | n/a | — | Pure vector maths on a JOML-backed class; a mod uses its own maths crate. `Transformation` is a plain record for display entities. |
| `transformPosition(Vector4f)` | n/a | — | Pure vector maths on a JOML-backed class; a mod uses its own maths crate. `Transformation` is a plain record for display entities. |
| `transformNormal(Vector3f)` | n/a | — | Pure vector maths on a JOML-backed class; a mod uses its own maths crate. `Transformation` is a plain record for display entities. |
| `rotateTransform(Direction)` | n/a | — | Pure vector maths on a JOML-backed class; a mod uses its own maths crate. `Transformation` is a plain record for display entities. |
| `blockCenterToCorner()` | n/a | — | Pure vector maths on a JOML-backed class; a mod uses its own maths crate. `Transformation` is a plain record for display entities. |
| `blockCornerToCenter()` | n/a | — | Pure vector maths on a JOML-backed class; a mod uses its own maths crate. `Transformation` is a plain record for display entities. |
| `applyOrigin(Vector3f)` | n/a | — | Pure vector maths on a JOML-backed class; a mod uses its own maths crate. `Transformation` is a plain record for display entities. |

## `ItemInstanceExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `canPerformAction(ItemAbility)` | Covered | `ItemPart::can_perform_action`, `block_tool_modification` | Per stack and plain string ability, as `canPerformAction(instance, ability)` above: every ability Horizon implements is asked. |
| `getTagEnchantments()` | Covered | `ItemStack::get` of `minecraft:enchantments` | The stack's own component, without hook edits. |
| `getEnchantmentLevel(Holder<Enchantment>)` | Covered | `get_enchantment_level`, `get_enchantment_level_for` | — |
| `getCraftingRemainder()` | Covered | `ItemPart::crafting_remainder` | — |

## `IRegistryExtension`

Registries are read through `Host::registry_entry`, `registry_entries`, `registry_protocol_id` and `registry_entry_in_tag` (`host/keys.rs`); a mod's own registry is `ModRegistry<T>`.

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `doesSync()` | n/a | — | Mod registries are local slot tables named in saves, and the mod check names mismatches (`mod_mismatch`); there is no per-registry sync flag. |
| `getMaxId()` | Covered | `registry_entries(registry).len()`, `registry_protocol_id` | Registry ids are dense (`registry_protocol_id` hands them out in order), so the entry count is the highest id plus one, which is what the method returns. |
| `addCallback(RegistryCallback<T>)` | Covered | `registry_entry_sealed` (`hooks/registry_entry_sealed.rs`) | Each entry of every registry is told once when the registries seal, with the registry name, the entry id and its index: the mod-declared registries in registration order when the parts install, and every built-in registry the loaded game holds (vanilla kinds, with the entries mods added to them in the loaded report's order, the entry's network id as its index) when the game loads its resources. Every mod hears every registry, so a mod filters on the name; nothing is walked when no mod listens. |
| `addCallback(Class<C>, C)` | Covered | `registry_entry_sealed`, `registry_baked` (`hooks/registry_baked.rs`), `registry_cleared` (`hooks/registry_cleared.rs`) | The three callback classes are the mod's own hook methods: `AddCallback` is `registry_entry_sealed`, `BakeCallback` is `registry_baked(registry, count)` after a registry's last entry, `ClearCallback` is `registry_cleared(registry)` before a registry that had sealed is sealed again (a resource reload). Proved by `registry_seal_all_tests`. |
| `addAlias(Identifier, Identifier)` | Covered | `Registrar::add_registry_alias(registry, old, new)` | For the mod's own entries in `minecraft:block`, `item`, `entity_type`, `block_entity_type` or a mod registry. Applied to chunk palettes, item stacks, saved entities and block entities, and through the shared `horizon_core::registry_alias` lookup to the data loaders: recipes (item and block ids anywhere in the file), loot tables and advancements (item, block and entity type ids), the tag loader's entries for block, item, fluid and entity type tags, and the command parser's item, block and registry-id arguments. The load refuses a target that is not registered, an old id that is a real entry, and loops. A `type` field and `#tag` references are never rewritten; the LAN tag sync's own vanilla-tag walk is not aliased. |
| `resolve(Identifier)` | Covered | `Host::registry_entry` | Follows the aliases a mod added (`add_registry_alias`), then looks the entry up by name; a Horizon registry entry is identified by that name, so this is the same lookup. |
| `resolve(ResourceKey<T>)` | Covered | `Host::registry_entry` | Same. |
| `getId(ResourceKey<T>)` | Covered | `Host::registry_protocol_id(registry, name)` | — |
| `getId(Identifier)` | Covered | `Host::registry_protocol_id(registry, name)` | — |
| `containsValue(T)` | Covered | `Host::registry_entry` | A registry entry is identified by its name, so membership is the `registry_entry` lookup; a mod has no other registry value to compare. |
| `getDataMap(DataMapType<T, A>)` | Covered | `host/data_maps.rs` (`data_map_value`, `data_map_entries`) | — |
| `getKeyOrNull(T)` | Covered | `RegistryEntry::id`, `key.id(host)` | — |

## `IMinecraftApiExtension`

| Method | Verdict | Horizon | Notes |
| --- | --- | --- | --- |
| `server()` | Covered | `Registrar::rpc_method`, `RpcMethodHandler::call_with_server` | A mod registers methods on the management JSON-RPC API (`mymod:get_power`, in its namespace, with a schema and an `RpcMethodHandler`), which the dedicated server dispatches to and lists in `rpc.discover`. The server calls `call_with_server(host, params)` with a `&mut dyn ServerHost` on the server thread; its default answers the old `call`, so existing handlers keep working. Server-pushed notifications are not covered. |
| `registryAccess()` | n/a | — | Handlers read registries through `Host`. |

## What the follow-up issues cover

[arismoko/horizon#1038](https://github.com/arismoko/horizon/issues/1038) (blocks) and
[arismoko/horizon#1039](https://github.com/arismoko/horizon/issues/1039) (items) were written from the earlier audit. Some of
their rows have landed or become partial since and should be narrowed when they are filed:

- **Changed on the block side:** `shouldCheckWeakPower` and `should_redstone_wire_connect_to` (the issue says
  reuse them) are Parts; `getFlammability` / `getFireSpreadSpeed` are now `fire_odds` (with position and face), with `is_fire_source`, `ignited_by_lava` and
  `on_caught_fire` for the other fire questions; `canSustainPlant` is `can_sustain_plant` (the soil) before `may_place_on` (the
  plant); `canHarvestBlock` is `can_harvest_block` before `player_harvest_check`; `isLadder` is `is_ladder`;
  `onTreeGrow` is `on_tree_grow`; `getToolModifiedState` is `tool_modified_state` before
  `block_tool_modification`; `onDestroyedByPlayer` is `on_destroyed_by_player`; `canBeConnectedTo` is
  `can_be_connected_to` (the target) before `connects_to` (the connector); `onBlockStateChange` is
  `on_block_state_change`, after `block_changed`; `rotate` is a worldgen Part method of the same name.
- **Changed on the item side:** `getEquipmentSlot` is `ItemResource::equippable_slot`; `getCraftingRemainder`
  has `ItemPart::crafting_remainder` plus content data and `host.item_crafting_remainder`; `canEquip` is `ItemPart::can_equip`; `getXpRepairRatio` is `ItemPart::xp_repair_ratio`.
- **Block group rows that still need their own answer:** `getBounceRestitution`,
  `isSlimeBlock`, `isStickyBlock`, `canStickTo` (all Partial or Missing above); `getWeakChanges` and
  `onNeighborChange` are now Part methods.
- **Item group rows that still need their own answer:** none;
  `canPerformAction`, `onEntityItemUpdate`, `doesSneakBypassUse` and `canBeHurtBy` are now Part methods.
- **Missing but not in either group:** the remaining block, entity, block-entity and fluid rows marked Missing
  above; they have no follow-up issue yet. The largest are the entity fluid queries, block entity model data and
  fluid tooltips.

### Resource-backed block-part checks

With `HORIZON_TEST_RESOURCES` pointing to prepared resources, run the tool and player-removal
fixtures together (including the ice-denial regression):

```sh
for suite in block_part_tool_tests player_destroy_tests; do
    cargo test -p horizon-client --lib "$suite" -- --ignored
done
```

These checks require prepared resources; they are not ordinary resource-free unit tests.

## IClientBlockExtensions: mining hit sound

| Method | Verdict | Horizon route |
| --- | --- | --- |
| `IClientBlockExtensions.playHitSound` | **Covered** | Client `BlockPart::play_hit_sound`, with state, position, face and `ClientHost`. Returning `Flow::Cancel` handles the hit and suppresses the default sound. Both local mining ticks and `ClientLevel.addBreakingBlockEffects` use the same sound helper. Sculk growth is outside this hook. |

## Client chunk events

This section is not an extension interface. It records where NeoForge's client-side `ChunkEvent` posts land in
Horizon, as arismoko/horizon#3425 asks.

| NeoForge | Verdict | Horizon route |
| --- | --- | --- |
| `ChunkEvent.Load` on the client (`isNewChunk` always false) | **Covered** | `client_chunk_load(dimension, chunk)`, once per adopted chunk packet after the column and its block entities are in the client level; a re-sent column is told again. |
| `ChunkEvent.Unload` on the client | **Covered, wider** | `client_chunk_unload(dimension, chunk)`, before the column's data is freed, on every route a column leaves by: the forget packet (NeoForge's only route), the view centre moving, the view radius shrinking and the client level going. |

Both are client-only, so the server's `chunk_load` and `chunk_unload` listeners are not called on a client. An
integrated world's own chunks are told only through the server hooks.

## IShearable: shearing entities

| Method | Verdict | Horizon route |
| --- | --- | --- |
| `IShearable.isShearable(player, item, level, pos)` | **Covered** | `EntityPart::is_shearable(host, entity, player, shears)`, server-side, asked by a player's shears and a dispenser's before `player_shear_entity` / `block_shear_entity`; the first part to answer wins, `None` leaves it to the species. A `false` from a part ends a player's click with nothing done. |
| `IShearable.onSheared(player, item, level, pos)` | **Covered** | `EntityPart::on_sheared(host, entity, player, shears)`, called on the part that said yes once the cancel hook passed; it returns the drops. |
| `IShearable.spawnShearedDrop(level, pos, drop)` | **Covered, engine-side** | The game spawns each returned drop one block above the entity with the sheep's random nudge, posts the shear game event and damages the shears. Not overridable per part. |

Vanilla's shearable species (sheep, mooshroom, snow golem, bogged, copper golem, sulfur cube) keep their own
shearing when no part answers. Entity parts are native-only, so wasm mods do not have these methods yet.

## `IFallableExtension`

| Method | Verdict | Horizon route |
| --- | --- | --- |
| `IFallableExtension.fallingTick(level, currentPosition, entity)` | Covered | Server `BlockPart::falling_tick` (`hooks/falling_tick.rs`), client `BlockPart::client_falling_tick` (`hooks/client_falling_tick.rs`) | Server: on the falling block's state, with its block position and entity handle and a `&mut dyn ServerHost`, for each tick that ends with it still in the air; not the landing, drop or removal tick. It is delivered after the ordered pass that ticked the falling block, so a write lands on the stored entity. Client: the window's own copy of a falling block (the client does simulate them between the server's updates) tells the state's part each airborne tick with its block position, position and velocity, and a `&mut dyn ClientHost` to draw with. The block belongs to the server, whose hook can write; a write to a client copy would be replaced by the next update, in any implementation. |

## `IBaseRailBlockExtension`

| Method | Verdict | Horizon route |
| --- | --- | --- |
| `getRailDirection(state, level, pos, cart)` | Covered | `BlockPart::rail_direction` (`hooks/rail_direction.rs`), on both sides with a `LevelSide`, starting from the `shape` property: the cart's movement asks with the cart wherever it reads the track under it, and `RailState` and a minecart item's placement ask with none. |
| `canMakeSlopes(state, level, pos)` | Covered | Server `BlockPart::rail_can_make_slopes` (`hooks/rail_can_make_slopes.rs`), asked as `RailState` would make the rail climb. |
| `isFlexibleRail(state, level, pos)` | Covered | Server `BlockPart::rail_flexible` (`hooks/rail_flexible.rs`), read into `RailState`'s straightness. |
| `isValidRailShape(shape)` | Covered | Server `BlockPart::rail_valid_shape` (`hooks/rail_valid_shape.rs`), with the rail's state, asked before `RailState` writes a shape; a refused shape keeps the current one. It starts false for a value the rail's `shape` property lacks, as NeoForge's default answers. |

A minecart now treats any block in `#minecraft:rails` built on `BaseRailBlock` as track (`BaseRailBlock.isRail`), where it used to accept only the four vanilla rail names.

## Container loot results

| Surface | Status | Contract |
|---|---|---|
| `container_loot_filled` | Implemented; Horizon addition | Server-side rolled list before shuffle and placement; blocks, chest minecarts and chest boats; each double-chest half separately. Only a player open that starts the fill names an opener. Oversized counts are trimmed and excess stacks discarded. |
| Global loot modifier data files (arismoko/horizon#1270) | Separate work | This hook exposes container results and does not load NeoForge modifier data files. |

## Standalone model baking

These are model-registration counterparts, not object-extension methods (arismoko/horizon#3430).

| NeoForge | Verdict | Horizon route |
| --- | --- | --- |
| `ModelEvent.RegisterStandalone.register` | **Covered for quad results** | Client `standalone_models` contract version 2 retains plain file ids in `models` and adds `forms: Vec<StandaloneModelForm>` on the same hook, with `RegistrationContext` on native and wasm. |
| `SimpleUnbakedStandaloneModel` with a `ModelState` | **Covered for quad results** | `Rotated { id, model, turns, uvlock }` uses the blockstate baker's centered negative XYZ quarter-turns and inverse face UV transform; no draw-pose substitution. |
| `UnbakedStandaloneModel.resolveDependencies` and quad composition | **Covered for declared file dependencies** | `Combined { id, parts }` loads all sources and their transitive dependencies, concatenates their quads and publishes one `ModelRef`. A missing dependency drops the entire form and logs its registering mod. |
| Mod-defined baked result type `T` | **Out of scope** | Horizon's standalone result is baked quads, not arbitrary mod-owned objects. |

The namespace rule, `RenderAssets::model` resolution and `model_baking_completed` publication
are unchanged. Forms rebake on every resource load; failed reloads leave old handles valid.
See [the model drawing guide](../../modding/src/how-to/client/model-drawing.md#bake-time-standalone-forms).

CPU proof selectors in `horizon-client-render` are
`models::catalog::standalone_tests::standalone_rotated_arrow_has_literal_geometry_and_world_locked_uvs`,
`models::catalog::standalone_tests::standalone_combined_keeps_both_cubes_and_rebakes_changed_dependencies`
and `models::catalog::standalone_tests::standalone_missing_dependency_drops_entire_form_and_logs_registering_mod`.
The resource-backed `horizon-client` test
`game::model_baking_completed_tests::standalone_forms_resolve_as_one_model_and_republish_after_resource_reload`
exercises real Game publication, model-registry lookup, distinct full-block/slab geometry,
missing-form refusal and stale/replacement handles. It requires `HORIZON_TEST_RESOURCES`
and `--ignored`. These are CPU/model-registry proofs, not GPU rendering or screenshot proof.

## Changes

- `onDamageTaken` is Covered by `EntityPart::on_damage_taken`; `canBoatInFluid` (both overloads) by `EntityPart::can_boat_in_fluid`. `IBlockEntityExtension.onLoad`, `onDataPacket` and `handleUpdateTag` are Covered by the existing `block_entity_on_load` and `block_entity_data_received` part methods (the notes had not caught up). The client library's loop lane now asks entity parts of the entity's type: `jumpInFluid`, `sinkInFluid`, `canSwimInFluidType`, `canDrownInFluidType` and `canTrample` are Covered by `entity_fluid_vertical`, `entity_can_swim_in_fluid`, `entity_can_drown_in_fluid` and `entity_can_trample`; `moveInFluid` is Covered by `entity_fluid_travel` (a part replaces the in-fluid step for the player or a mob).
- `isScaffolding` is Covered by `BlockPart::is_scaffolding`, asked after the scaffolding block class's answer, so a template-built mod block still starts true.
- `sendPairingData`, `canStartSwimming`, `getFluidMotionScale`, `getClassification`, `getBlockBounciness` and `copyAttachmentsFrom` are Covered by entity part methods of the same names; `ILivingEntityExtension.canSwimInFluidType` names that hook too.
- `addRunningEffects` is Partial through `BlockPart::add_running_effects` (no runner argument).
- `getRelocability` is Covered through `BlockPart::block_relocatable` (unchanged, assembly) and the new `block_relocatable_in_level` (pistons and assembly).
- `collisionExtendsVertically` and `getBubbleColumnDirection` are Covered by `BlockPart::collision_extends_vertically` and `BlockPart::bubble_column_direction`, asked after the block tags (`fences`, `walls`, `enables_bubble_column_push_up`, `enables_bubble_column_drag_down`) gave vanilla's answer; a mod's block can still join the tags.
- `onAnimalArmorTick` is Covered by `ItemPart::animal_armor_tick`.
- `getSweepHitBox` is Partial through `ItemPart::sweep_hit_box`; `applyStructureRotation` was already answered by a block entity type's `transform` and is Covered.
- `enchant_power_bonus` contract v2 widens server to both sides: client enchant particles now consume the shared power answer through a per-game cache, rebuilt after parts reload or complete server-tag publication, including tag-update listeners (arismoko/horizon#3749).
- `shouldRiderSit` and `canRiderInteract` are Covered through the entity part methods `rider_sits` and `rider_can_interact` (a server tells its Horizon clients the standing riders, and enforces the interact answer for every guest); `captureDrops` is Covered through `host.entity_capture_drops` and `host.entity_take_captured_drops` (boats, minecarts and item frames included); `revive` is n/a (removal is final); `getSoundFromFluidType` is Covered by the fluid file's `swim_sound` and `splash_sound`.
- `getDefaultAttributeModifiers` and `getAttributeModifiers()` are Covered by `ItemPart::default_attribute_modifiers` (the engine's modifier boundary asks the parts before the global event); `getEntityLifespan` by `ItemPart::item_lifespan` (the item entity's own despawn age); `supportsEnchantment` by `ItemPart::supports_enchantment` (answers stored per item and enchantment when parts install, read by `can_enchant`); `isGazeDisguise` and the mob side of `canWalkOnPowderedSnow` by per-item flag tables (`item_flags`) filled when parts install; `onDestroyed` now passes the item entity's id; the fluid `appendHoverText` is Covered by `FluidPart::fluid_hover_text`. `Item.appendHoverText` has no `IItemExtension` row: `ItemPart::tooltip` already answers it.

Rows flipped in the extension-partials pass: `setDamage` (the `/item modify` function, loot functions and the repair recipe's result join the funnel), `onDataPacket` and `handleUpdateTag` (`block_entity_receive_tag`: the part decides what the arriving tag makes of the entity, `block_entity_data_received` still follows), both `IMenuTypeExtension.create` rows (`menu_client_open`), the four render-data accessors (`RenderKey<T>`) and both `addCallback` rows (`registry_entry_sealed`).

## Remaining partials

Classified after the extension rows above were re-read against the code, and the (c) rows reviewed a second time with the question "could a mod get the same capability by another route?". Classes: (a) cheap, a missing argument, a per-type, per-item or per-block route through an existing part family, a host query, or a stale note; (b) deep, needs new engine plumbing; (c) inherent, the capability itself cannot exist in Horizon (the reason says what is impossible and what a mod does instead). Rows flipped to Covered in a pass are not repeated.

None: every applicable method is Covered. The flips of the last passes are listed below.

Rows flipped in the last pass: `onDataPacket` and `handleUpdateTag` (`block_entity_receive_tag`, the part decides what an arriving tag makes of the entity), both `IMenuTypeExtension.create` (`menu_client_open` with the server's extra bytes), both `addCallback` (`registry_entry_sealed`, mod registries), the render-data accessors (`RenderKey<T>`), `setDamage` (loot, `/item modify` and repair crafting routed through the funnel), `shouldDisplayFluidOverlay`, `shouldHideAdjacentFluidFace` and `collectDynamicTintValues` (per-position answers in the mesh snapshot), `send` with a listener, both `sendBundled` and `server()`.

Rows flipped in the second deep-plumbing pass: `setDamage` (`set_damage`, one funnel for the engine's damage writes), the three armour model methods (the inventory's player box and the mount menu preview run `armor_model_submit` too), the five `IAttributeExtension` formatters (`attribute_modifier_format`) and both `addToTooltip` (`item_resource_component_tooltip`).

Rows flipped in the deep-plumbing pass: `shouldRiderSit` and `canRiderInteract` (`horizon:rider_poses`, host-side enforcement), `moveInFluid` (`entity_fluid_travel`), `addAlias` (the shared `registry_alias` lookup in the data loaders) and `addInvalidationListener` (`tags_changed`); `fallingTick` now also reaches the client (`client_falling_tick`, read-only) and stays Partial as class (c).

Rows flipped in the model-data and aux-light pass: block `getModelData` (`block_state_model_data`) and both `getAuxLightManager` (the light engine's own emitter, `Chunk::aux_emission`; the mesher-side flood is gone).

Rows flipped in this pass: `getAdjacentBlockPathType` (`IFluidExtension` and `IFluidStateExtension`, the hook gained `mob` and went to contract 2) and `invalidateCapabilities(ChunkPos)`.

Rows flipped in the plumbing pass: `isBurning` (projectiles and vehicles), `onCaughtFire` (lava, lightning, flint and steel, fire charges, dispensers, TNT), `canEntityDestroy` (every mob break), `getMapColor` (`map_color`, `map_color_at`), `getRelocability` (pistons, through the new `block_relocatable_in_level`) and the fluid `getExplosionResistance` (the block part on the fluid's block).

Rows flipped in the cheap-partials pass: `isScaffolding` (`is_scaffolding`), `hasCustomEntity` and `createEntity` (`create_item_entity`), `canPerformAction` (both, the tool abilities), `captureDrops` (both, boats, minecarts and item frames), `getPickupSound` (`bucket_pickup_sound`), `getSortOrder` (`effect_sort_order`) and `sendToTrackingPlayersAndSelf` (`send_tracking_entity_and_self`). The attribute formatter rows and `addInvalidationListener` were looked at and stay Partial, reclassified above.

Rows flipped in the second review of the (c) rows: `collisionExtendsVertically` (`collision_extends_vertically`) and `getBubbleColumnDirection` (`bubble_column_direction`) gained per-state parts that are asked after the tags, as NeoForge asks the block; `playFallSound` and `playStepSound` (a part chooses the sound, or silence with volume 0), `onDestroyedByPushReaction` (the destroyed cell is always overwritten by the moving block, so nothing more is observable), `onDataPacket` and `handleUpdateTag`, `extractOverlay`, the block getter's `getModelData`, `getModelDataManager`, the level's `getSessionData`, `getMaxId`, `resolve` (both), `containsValue` and `fallingTick` were judged Covered because a mod answers the same question at the same moment for its own object. The rows that stay Partial carry a sharper reason above; five that were called inherent are reclassified (b) because the obstacle is plumbing, not impossibility.

## Additions for ports of vanilla-block mods

Block and level behaviours that are vanilla `Block`/`Level` methods rather than extension methods, added so a port does not need a workaround. Each has a game test. None of them changes a table row above.

- `Block.onRemove` / `affectNeighborsAfterRemoval` with a writing host: `BlockPart::on_remove` (`hooks/on_remove.rs`). Heard when a `Level.setBlock` with the neighbour or piston flag replaces the block with another one, after the block entity is gone and before the neighbours hear of it; the level host writes and schedules ticks. Use it instead of queueing cleanup for the next tick.
- `Block.animateTick`: `BlockPart::animate_tick` (`hooks/animate_tick.rs`), client. Heard for each of the client's random display-tick picks (667 within 15 and 667 within 31 blocks of the player) that lands on a block with a part, with a `ClientHost` to draw through. A mod no longer needs to sample the world itself.
- `EntityType.getCategory` by key: `Host::entity_type_category(id)`.
- Arming `VillageSiege`: `LevelRef::arm_village_siege` (`level_arm_village_siege`), the equivalent of setting `siegeState` and clearing `hasSetupSiege`.
- `Level.playSound(except, ...)`: `LevelRef::play_sound_except` (`level_play_sound_except`), by player UUID; only LAN guests can be excluded, since the host's own player is not sent this queue.
- `ClipContext.Fluid`: `ClipFluid::SourceOnly`, `Any` and `Water` on `LevelRef::clip`.
- `PlayerSpawnPhantomsEvent.getPlayer().position()`: `player_spawn_phantoms` version 2 adds `position: [f64; 3]` beside the block `pos`.

Already answered, which a port may have missed: dimension ids of custom levels (`LevelDimension::key().id()`), a mod logger (`Messages::console_log`, server side), textured world quads (`RenderPipeline::textured` with `WorldDrawContext::pipeline_quads`), unsaved per-block-entity fields (`BlockEntityPartState` over an `AttachmentType` with no codec, native mods), and typed client settings with a page in Options > Mods (`register_setting`).
## Mod GUIs without the player inventory (2026-12-03)

Routes that moved for menus that are not tied to the player inventory (how-to: `docs/modding/src/how-to/mod-guis.md`):

- A content `MenuType` declaration takes `slots: 0` and `player_inventory: false | {x, y}`: the menu then has container slots only (the 36 inventory slots stay in the packet list as hidden slots no click or shift-click reaches), or the inventory at a place the menu type chooses. `Screen` is unchanged, so compiled guests keep working; the declaration is a side table read by the menu engine and the screen layout.
- `AbstractContainerMenu.clickMenuButton` for a menu with no block: `MenuPart::menu_button_clicked` (`hooks/menu_button_clicked.rs`, scoped to the menu type), asked after the `handleContainerButtonClick` checks (window is the open menu, not a spectator, still valid). A block's menu keeps `menu_button`.
- `ContainerData` of a menu with no block entity: `ServerHost::menu_set_data` (server, sent as `ContainerSetData`) and `ClientHost::screen_data` (client read).
- Widgets: `Checkbox` and `Slider` join `Button` and `TextField` in `Widgets` (`DrawContext::widget_checkbox`, `widget_slider`), with focus, keyboard and narration.
- Client-only screens: `mod_screen_open`/`mod_screen_close` already existed; `mod_screen_set_pauses` adds the pause choice.

## Additions for logistics ports (2026-12-03)

Routes a port of a belt-and-funnel mod needed. None of them changes a table row above.

- `Entity.move(MoverType.SELF, delta)`: `ServerHost::entity_move_by(entity, delta) -> Option<[f64; 3]>` (the displacement made; the collision scan stops and steps it, `entity_move` listeners are asked, the ground flag follows) and `entity_set_on_ground`. Works for any entity the game simulates and for players on the server, who are told their new position as `entity_teleport_to` tells it. Use it instead of `entity_teleport_to` (no collision) or `entity_push` (a velocity).
- `Block.entityInside` with a writing host: `BlockPart::entity_inside_after` (`hooks/entity_inside_after.rs`). The mid-walk `entity_inside` stays the vanilla-order, read-only callback with queued writes; this one is told of the same contact once the entity's batch has ticked, with a `&mut dyn ServerHost` and the entity's `EntityRef`, for items, mobs, players and projectiles. A mod no longer scans `entities_in` over its blocks each tick.
- A block entity reaching its own data during its tick: `block_entity(level, pos)` answers the ticking entity's own position and its `data`, `merge_data` and `replace_data` act on the tick's state. A read sees what the tick began with and the host writes made since (the part's own edits to `event.entity` show at the tick's end); a write is kept when the tick ends, laid under the part's own edit of the same key, and kept on an `Unchanged` reply. Item slots stay the part's (`Items` is refused). Its other handle methods still find nothing in that call. `block_entity_tick_self_tests` proves it.
- The data of a block entity that is being removed: `BlockPart::on_remove` runs after it is gone, but `pre_remove_side_effects` is told of the entity just before (`ModBlockEntity` with its `nbt`, items and data), so a part that must act on its contents in `on_remove` keeps what it needs from there.
- Fluid ids: `Host::fluid_key_id(key)` (the `keys` area, on `Host`) names the `FluidKey` that `LevelRef::fluid_state` gives, and `Host::fluid_in_tag(id, tag)` answers tag membership, so modded fluids work as catalysts.
- Item max stack size: `Host::stack_max_stack_size(&stack)` (the stack's `max_stack_size` component over its item's default) and `Host::max_stack_size(item)`.
- Per-entity persistent mod data without a type per field: one `AttachmentType<Compound>` with a pass-through codec, documented in `docs/modding/src/concepts/attachments.md` ("A raw compound on any entity"); item entities included.
- Writing an item's data components from a click handler: build the changed stack (`let mut s = stack.clone(); s.set_components(patch)`) and write it with `ServerHost::player_update_inventory_slot(player, slot, s)`, where `slot` is `player_selected_slot` for the main hand (40 for the off hand). It is the in-place write: no equip sound or game event, and the client's slot follows with the tick's sync.
- A state-dependent render shape: the block property `render_shape_when` (`{ "property": "casing", "values": ["true"], "shape": "MODEL" }`, `RenderShapeWhen` in a content declaration) gives the states whose own property is one of the values another `render_shape`; the other states keep `render_shape` or the template's.
- Texture scrolling: `TerrainModelOptions::with_uv_shift` already shifts one sprite's UVs per draw (`TerrainUvShift`: source sprite, target sprite, scale, offset). A model with two scrolling sprites is drawn once for each, or split into one model per sprite.
