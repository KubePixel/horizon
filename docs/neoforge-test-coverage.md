# NeoForge test coverage

What is tested of everything Horizon answers from NeoForge. Generated: `python tools/neoforge_test_coverage.py` (static analysis of test sources, nothing is run). Machine-readable: [neoforge-test-coverage.tsv](neoforge-test-coverage.tsv). Work packages that close the gaps: [design/mod-api/test-packages/](design/mod-api/test-packages/).

## How evidence is classified

A test is a `#[test]` fn, `#[ignore = "daily"]` ones included (they count; the TSV column `daily_only` marks units whose best evidence is only daily tests; tests ignored for another reason are listed below). The scan covers every crate and `launcher`, native and wasm, client and server.

**Method.** Each file's test region (the whole file for `*_test(s).rs`, `tests/`, `fixtures/`; the part after `#[cfg(test)]` otherwise) is parsed into fns: free fns, inherent methods and trait-impl methods (owner = the impl's type). A test is the union of its own body and everything it reaches:
- helper fns: an identifier naming a fn of the same file (any name but a few common ones such as `new`), or of another file of the same module tree (the directory, its parent and its `test*` subdirectories) when the name is snake_case and 6+ chars; followed transitively (breadth first, cap 1000 fns per test; a name used by more than 10 test regions is shared infrastructure and is not followed across files);
- string-named child tests: `in_own_process("child_body", ...)` and similar reach the fn with that name; closures are part of the body anyway;
- fixture types: a test-only `struct X; impl BlockPart for X { fn friction(..) }` (any trait or inherent impl) belongs to every test that names `X`, directly or through a reached helper; its methods count as the listeners that test installs (`fn <hook>` defined) and its bodies are scanned too.

A test is then evidence for a hook when that union names `fire_<hook>`, `native_<hook>`, `HookId::<Hook>`, defines the listener `fn <hook>`, calls `.<hook>(` or contains `"<hook>"`; or when its file defines the listener `fn <hook>(&self ...)` and the test installs mod parts (`via_file`, at most 6 listeners per file). Host and Registrar methods match on `.method(` calls.

- `behaviour`: engine-crate test, a mod listener (or the hook id) in play, and an assertion (in the test or a reached helper) that is not only about a call counter.
- `dispatch`: the route is reached but the engine's behaviour is not asserted: wire-layout and wasm loopback tests, tests in mod-API plumbing crates (`horizon-mod-vocab/api/api-gen/wasm/package/...`), counter-only assertions, tests without assertions.
- `none`: no test names the route. An event, row or system takes the best strength of its routes; a row naming no resolvable API is `none`.
- All 896 hooks also have a generated dispatch fixture (`crates/horizon-mod-api-gen/dispatch-tests`, stubs compile and dispatch); it is a baseline and not counted.
- Remaining limits: reach is by name, not by type checking, so it over-approximates (a common helper name or a fixture type name shared by two files of a tree attributes both) and under-approximates when a helper lives outside the module tree, is named by a macro or constant, or a route is exercised only by a hook that the listener never names; a helper's assertion is credited to every test calling it even if that assertion is about another route; data fields and systems are matched by name patterns and are coarse; client vs server comes from the test body (`with_client_game`, `LoopSide::Client`, client-only crates), not from the hook. `python tools/neoforge_test_coverage.py --self-test` checks each resolution rule on synthetic snippets.

Tests scanned: 22931 `#[test]` fns in 3876 files (2931 wasm, 20000 native, 5304 client-side).

## Totals

| Units | Count | behaviour | dispatch | none | behaviour % |
| --- | ---: | ---: | ---: | ---: | ---: |
| hooks (all declared) | 924 | 767 | 79 | 78 | 83% |
| NeoForge events | 379 | 320 | 33 | 26 | 84% |
| extension rows (Covered) | 394 | 380 | 4 | 10 | 96% |
| parity systems | 47 | 43 | 2 | 2 | 91% |

Events: 389 total, 10 "not needed" are excluded above. Extension rows: Covered rows of the page (394 including the 56 state mirrors). Systems: parity rows that name a pattern; rows that only point at the event and extension tables are left out.

### Moved to behaviour since the previous run (method change or new tests)

| Area | hooks | events | extension rows | systems |
| --- | ---: | ---: | ---: | ---: |
| commands | - | - | - | - |
| menus | - | - | - | - |
| block entities | 4 | - | - | - |
| fluids | 8 | 1 | - | - |
| networking | - | - | - | - |
| registries | - | - | - | - |
| lifecycle | 3 | 1 | - | - |
| client rendering | - | - | - | - |
| players | 3 | - | - | - |
| living | - | - | - | - |
| entities | - | - | - | - |
| items | - | - | - | - |
| blocks | 2 | - | 2 | - |
| data | - | - | - | - |
| world | 3 | - | - | - |
| other | - | - | - | - |
| total | 23 | 2 | 2 | 0 |

### Regression list

Routes earlier versions of the tool wrongly reported as `none` / `dispatch`; each must be `behaviour`: `rail` ok, `is_sticky_block` ok, `is_slime_block` ok, `state_at_viewpoint` ok, `can_harvest_block` ok, `friction` ok, `block_bounciness` ok, `wire` ok, `block_relocatable` ok, `light_emission` ok, `ladder` ok, `on_stop_using` ok, `animal_armor_tick` ok, `glide_damage` ok, `entity_struck_by_lightning` ok, `living_use_totem` ok, `capture_drops` ok.

### Native vs wasm, client vs server

| Units with behaviour evidence | native | wasm | client | server | native-only (no wasm at all) | wasm-only |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| hooks (all declared) | 663 | 386 | 577 | 435 | 298 | 113 |
| NeoForge events | 283 | 188 | 230 | 226 | 101 | 44 |
| extension rows (Covered) | 350 | 174 | 362 | 184 | 175 | 30 |
| parity systems | 43 | 27 | 34 | 41 | 13 | 0 |

Hooks declared `side = "both"`: 127; with a client-side test of any kind: 111; with behaviour on the client: 105; server behaviour: 62.

## By area

Counts are behaviour / dispatch / none. Hook areas come from the hook's scope and name keywords (heuristic, first matching rule); extension rows from their interface; events from their first route.

| Area | hooks | events | extension rows | systems |
| --- | ---: | ---: | ---: | ---: |
| commands | 8/1/1 | 5/1/1 | 4/0/0 | 2/0/0 |
| menus | 30/6/4 | 8/0/0 | 4/0/0 | 1/1/0 |
| block entities | 31/0/0 | 2/0/0 | 8/0/1 | - |
| fluids | 31/0/0 | 7/0/0 | 18/0/0 | 3/0/0 |
| networking | 6/2/0 | 6/1/0 | 6/0/2 | 2/0/1 |
| registries | 31/4/6 | 21/6/3 | 22/0/0 | 2/0/0 |
| lifecycle | 17/0/0 | 11/0/0 | - | 1/0/0 |
| client rendering | 122/12/14 | 75/6/11 | 46/4/2 | 12/0/0 |
| players | 82/21/15 | 32/11/3 | 6/0/3 | 1/0/0 |
| living | 91/2/2 | 45/0/0 | 13/0/0 | 4/0/0 |
| entities | 64/4/2 | 27/1/0 | 34/0/0 | - |
| items | 41/10/9 | 17/4/2 | 82/0/0 | 1/0/0 |
| blocks | 77/0/2 | 13/0/0 | 122/0/2 | 0/0/1 |
| data | 21/3/1 | 11/1/0 | 2/0/0 | 11/1/0 |
| world | 20/1/0 | 13/0/0 | 13/0/0 | 1/0/0 |
| other | 95/13/22 | 27/2/6 | - | 2/0/0 |

### commands

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `PermissionsChangedEvent` | event | none | none | none | 0 | permissions_changed |
| `RegisterClientCommandsEvent` | event | dispatch | dispatch | dispatch | 4 | register_client_commands |
| `CommandEvent` | event | behaviour | behaviour | behaviour | 17 | player_command |
| `Commands (`RegisterCommandsEvent`, client commands, argument types)` | system | behaviour | behaviour | none | 4 | register_commands|client_commands|command_argument |
| `EntityTeleportEvent.TeleportCommand` | event | behaviour | behaviour | none | 12 | teleport_command |
| `ICommandSourceExtension.getGameProfile()` | extension | behaviour | behaviour | behaviour | 1251 | Player,player_profile,player |
| `ICommandSourceStackExtension.getAdvancement(Identifier)` | extension | behaviour | none | behaviour | 2 | advancement |
| `ICommandSourceStackExtension.getScoreboard()` | extension | behaviour | behaviour | behaviour | 59 | team |
| `ICommandSourceStackExtension.getSourceProfile()` | extension | behaviour | behaviour | behaviour | 400 | Player,player_profile |
| `PermissionGatherEvent.Handler` | event | behaviour | behaviour | behaviour | 3 | register_permission_handler |
| `PermissionGatherEvent.Nodes` | event | behaviour | behaviour | behaviour | 3 | register_permission_node |
| `Permissions (`PermissionAPI`)` | system | behaviour | behaviour | behaviour | 32 | permission |
| `RegisterCommandsEvent` | event | behaviour | behaviour | behaviour | 18 | register_commands |

### menus

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `Built-in registries (`DeferredRegister`: blocks, items, entities, BEs, menus, sounds, particles, effects…)` | system | dispatch | dispatch | dispatch | 7 | registrar|register_(block|item|entity|menu|sound|particle|effect)|decl |
| `Client extensions: effects (visibility, HUD and inventory icons)` | system | behaviour | behaviour | behaviour | 5 | effect_hud|effect_icon|client_mob_effect|effect_visib |
| `IMenuProviderExtension.shouldTriggerClientSideContainerClosingOnOpen()` | extension | behaviour | none | behaviour | 27 | player_open_mod_menu |
| `IMenuProviderExtension.writeClientSideData(AbstractContainerMenu, RegistryFriendlyByteBuf)` | extension | behaviour | none | behaviour | 27 | player_open_mod_menu |
| `IMenuProviderExtension.writeClientSideData(ServerPlayer, AbstractContainerMenu, RegistryFriendlyByteBuf)` | extension | behaviour | none | behaviour | 27 | player_open_mod_menu,menu_extra_data |
| `IMenuTypeExtension.create(windowId, inventory, buffer)` | extension | behaviour | behaviour | none | 1 | menu_client_open |
| `PlayerContainerEvent` | event | behaviour | behaviour | behaviour | 48 | menu_closed,player_container_close,player_container_open |
| `PlayerContainerEvent.Close` | event | behaviour | behaviour | behaviour | 40 | menu_closed,player_container_close |
| `PlayerContainerEvent.Open` | event | behaviour | none | behaviour | 8 | player_container_open |
| `PlayerSwitchHotbarSlotEvent.Post` | event | behaviour | none | behaviour | 1 | player_switch_hotbar_slot_post |
| `PlayerSwitchHotbarSlotEvent.Pre` | event | behaviour | none | behaviour | 1 | player_switch_hotbar_slot_pre |
| `RegisterMenuScreensEvent` | event | behaviour | none | behaviour | 1 | menu_screen |
| `RegisterRecipeBookSearchCategoriesEvent` | event | behaviour | behaviour | none | 6 | recipe_book_categories |
| `ScreenEvent.RenderInventoryMobEffects` | event | behaviour | behaviour | none | 2 | screen_render_inventory_mob_effects |

### block entities

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `IBlockEntityExtension.getPersistentData()` | extension | none | none | none | 0 | BlockEntity |
| `BlockEntityTypeAddBlocksEvent` | event | behaviour | behaviour | behaviour | 7 | block_entity_type_add_blocks |
| `EntityRenderersEvent.RegisterRenderers` | event | behaviour | behaviour | behaviour | 892 | block_entity_submit,register_entity_renderers |
| `IBlockEntityExtension.applyStructureRotation(mirror, rotation)` | extension | behaviour | behaviour | behaviour | 3708 | block_entity_type,block |
| `IBlockEntityExtension.getModelData()` | extension | behaviour | behaviour | none | 2 | block_model_data |
| `IBlockEntityExtension.handleUpdateTag(input)` | extension | behaviour | behaviour | behaviour | 33 | block_entity_receive_tag |
| `IBlockEntityExtension.invalidateCapabilities()` | extension | behaviour | behaviour | behaviour | 244 | invalidate_capabilities,levels |
| `IBlockEntityExtension.onChunkUnloaded()` | extension | behaviour | behaviour | none | 2 | on_chunk_unloaded |
| `IBlockEntityExtension.onDataPacket(connection, input)` | extension | behaviour | behaviour | behaviour | 39 | block_entity_receive_tag,block_entity_data_received |
| `IBlockEntityExtension.onLoad()` | extension | behaviour | behaviour | behaviour | 11 | block_entity_on_load |
| `IBlockEntityExtension.requestModelDataUpdate()` | extension | behaviour | behaviour | behaviour | 30 | request_model_data_update |

### fluids

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `BlockEvent.FluidPlaceBlockEvent` | event | behaviour | behaviour | none | 9 | fluid_place_block |
| `Capabilities (item / fluid / energy on blocks, entities, items)` | system | behaviour | behaviour | behaviour | 67 | capabilit |
| `Client extensions: fluids (textures, tint, fog)` | system | behaviour | behaviour | behaviour | 19 | fluid_model|fluid.*fog |
| `CreateFluidSourceEvent` | event | behaviour | behaviour | none | 1 | create_fluid_source |
| `Fluid types (`FluidType`)` | system | behaviour | behaviour | behaviour | 212 | fluid_type|fluid_file|fluid |
| `FluidTooltipEvent` | event | behaviour | behaviour | none | 3 | fluid_tooltip |
| `IBucketPickupExtension.getPickupSound(BlockState)` | extension | behaviour | behaviour | behaviour | 1300 | bucket_pickup_sound,tags,fluid_pickup_sound,fluid |
| `IFluidExtension.appendHoverText(stack, context, display, lines, flag)` | extension | behaviour | behaviour | none | 5 | fluid_hover_text,fluid_tooltip |
| `IFluidExtension.canConvertToSource(state, level, pos)` | extension | behaviour | behaviour | none | 6 | fluid_rules,create_fluid_source |
| `IFluidExtension.canExtinguish(state, level, pos)` | extension | behaviour | behaviour | none | 7 | can_extinguish |
| `IFluidExtension.canHydrate(state, level, pos, farmland)` | extension | behaviour | behaviour | none | 7 | can_hydrate |
| `IFluidExtension.getAdjacentBlockPathType(state, level, pos, mob, pathType)` | extension | behaviour | behaviour | none | 3 | adjacent_block_path_type |
| `IFluidExtension.getBlockPathType(state, level, pos, mob, canFloat)` | extension | behaviour | behaviour | none | 14 | path_type,block_path_type |
| `IFluidExtension.getExplosionResistance(state, level, pos, explosion)` | extension | behaviour | behaviour | behaviour | 63 | explosion_resistance |
| `IFluidExtension.getFluidType()` | extension | behaviour | behaviour | none | 8 | fluid_states,type_properties |
| `IFluidExtension.supportsBoating(state, boat)` | extension | behaviour | behaviour | behaviour | 16 | supports_boating |
| `IFluidStateExtension.canConvertToSource(ServerLevel, BlockPos)` | extension | behaviour | behaviour | none | 5 | fluid_rules |
| `IFluidStateExtension.canExtinguish(BlockGetter, BlockPos)` | extension | behaviour | behaviour | none | 7 | can_extinguish |
| `IFluidStateExtension.canHydrate(BlockGetter, BlockState, BlockPos)` | extension | behaviour | behaviour | none | 7 | can_hydrate |
| `IFluidStateExtension.getAdjacentBlockPathType(BlockGetter, BlockPos, Mob, PathType)` | extension | behaviour | behaviour | none | 3 | adjacent_block_path_type |
| `IFluidStateExtension.getBlockPathType(BlockGetter, BlockPos, Mob, boolean)` | extension | behaviour | behaviour | none | 10 | path_type |
| `IFluidStateExtension.getExplosionResistance(BlockGetter, BlockPos, Explosion)` | extension | behaviour | behaviour | behaviour | 63 | explosion_resistance |
| `IFluidStateExtension.getFluidType()` | extension | behaviour | behaviour | none | 8 | fluid_states,type_properties |
| `IFluidStateExtension.supportsBoating(AbstractBoat)` | extension | behaviour | behaviour | behaviour | 16 | supports_boating |
| `RegisterCauldronFluidContentEvent` | event | behaviour | behaviour | none | 2 | register_cauldron_fluid_content |
| `RegisterCauldronInteractionEvent.Interaction` | event | behaviour | behaviour | none | 13 | register_cauldron_interaction |
| `RegisterClientExtensionsEvent` | event | behaviour | behaviour | behaviour | 1167 | fluid |
| `RegisterFluidModelsEvent` | event | behaviour | behaviour | behaviour | 4 | register_fluid_models |

### networking

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `Config (`ModConfigSpec`, sync to client)` | system | none | none | none | 0 | mod_config|config_sync|configspec|mod_configs |
| `IServerChunkCacheExtension.sendToTrackingPlayers(Entity, CustomPacketPayload)` | extension | none | none | none | 0 | send_tracking_entity |
| `IServerCommonPacketListenerExtension.send(CustomPacketPayload)` | extension | none | none | none | 0 | send_payload |
| `PlayerNegotiationEvent` | event | dispatch | dispatch | dispatch | 30 | player_login |
| `Configuration tasks` | system | behaviour | behaviour | behaviour | 3 | configuration_task|config_task |
| `IServerChunkCacheExtension.sendToTrackingPlayersAndSelf(Entity, CustomPacketPayload)` | extension | behaviour | behaviour | none | 1 | send_tracking_entity_and_self |
| `IServerCommonPacketListenerExtension.send(CustomPacketPayload, ChannelFutureListener)` | extension | behaviour | behaviour | none | 2 | send_payload_tracked,payload_send_status |
| `IServerCommonPacketListenerExtension.send(Packet<?>, ChannelFutureListener)` | extension | behaviour | behaviour | behaviour | 868 | player_send_packet,player |
| `IServerConfigurationPacketListenerExtension.finishCurrentTask(ConfigurationTask.Type)` | extension | behaviour | behaviour | behaviour | 1950 | finish,finish_configuration_task,finish_configuration_task |
| `IServerGamePacketListenerExtension.sendBundled(CustomPacketPayload...)` | extension | behaviour | behaviour | none | 1 | send_payloads_bundled |
| `IServerGamePacketListenerExtension.sendBundled(Iterable<CustomPacketPayload>)` | extension | behaviour | behaviour | none | 1 | send_payloads_bundled |
| `ModMismatchEvent` | event | behaviour | behaviour | dispatch | 24 | mod_mismatch |
| `Networking (`RegisterPayloadHandlersEvent`)` | system | behaviour | behaviour | behaviour | 199 | payload |
| `OnDatapackSyncEvent` | event | behaviour | behaviour | behaviour | 4 | datapack_sync |
| `RegisterClientPayloadHandlersEvent` | event | behaviour | behaviour | behaviour | 34 | payload_handlers |
| `RegisterConfigurationTasksEvent` | event | behaviour | behaviour | none | 2 | register_configuration_task |
| `RegisterPayloadHandlersEvent` | event | behaviour | behaviour | behaviour | 34 | payload_handlers |
| `RegisterRpcSchemaEvent` | event | behaviour | behaviour | none | 3 | rpc_method |

### registries

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `RegisterColorHandlersEvent.ColorResolvers` | event | none | none | none | 0 | register_color_resolvers |
| `RegisterParticleGroupsEvent` | event | none | none | none | 0 | register_particle_groups |
| `RegisterParticleProvidersEvent` | event | none | none | none | 0 | register_particle_providers |
| `EntityAttributeCreationEvent` | event | dispatch | dispatch | none | 3 | declare_entity_attributes |
| `RegisterColorHandlersEvent.BlockTintSources` | event | dispatch | dispatch | none | 1 | register_block_tint_sources |
| `RegisterJsonAnimationTypesEvent` | event | dispatch | none | dispatch | 2 | register_json_animation_types |
| `RegisterRenderPipelinesEvent` | event | dispatch | none | dispatch | 2 | register_render_pipelines |
| `RegisterSpawnPlacementsEvent` | event | dispatch | dispatch | none | 2 | declare_spawn_placement |
| `RegisterSpecialModelRendererEvent` | event | dispatch | none | dispatch | 1 | register_special_model_renderer |
| `Custom registries (`NewRegistryEvent`)` | system | behaviour | behaviour | behaviour | 19 | mod_registr|declare_mod_registry|modregistry |
| `Datapack registries` | system | behaviour | behaviour | none | 33 | datapack_registr |
| `EntityRenderersEvent.AddLayers` | event | behaviour | behaviour | dispatch | 19 | register_entity_layers |
| `EntityRenderersEvent.RegisterLayerDefinitions` | event | behaviour | behaviour | dispatch | 19 | register_layer_definitions |
| `IFriendlyByteBufExtension.readArray(IntFunction<T[]>, StreamDecoder<? super FriendlyByteBuf, T>)` | extension | behaviour | behaviour | behaviour | 776 | list |
| `IFriendlyByteBufExtension.readMap(StreamDecoder<? super FriendlyByteBuf, K>, BiFunction<FriendlyByteBuf, K, V>)` | extension | behaviour | behaviour | behaviour | 10201 | map |
| `IFriendlyByteBufExtension.writeArray(T[], StreamEncoder<? super FriendlyByteBuf, T>)` | extension | behaviour | behaviour | behaviour | 3164 | list,items |
| `IFriendlyByteBufExtension.writeByte(byte)` | extension | behaviour | behaviour | behaviour | 184 | u8,i8 |
| `IFriendlyByteBufExtension.writeMap(Map<K, V>, StreamEncoder<? super FriendlyByteBuf, K>, TriConsumer<FriendlyByteBuf, K, V>)` | extension | behaviour | behaviour | behaviour | 10201 | map |
| `IHolderExtension.getKey()` | extension | behaviour | behaviour | behaviour | 5352 | id |
| `IHolderExtension.key()` | extension | behaviour | behaviour | behaviour | 5352 | id |
| `IHolderExtension.keyOrNull()` | extension | behaviour | behaviour | behaviour | 5352 | id |
| `IHolderLookupProviderExtension.holder(ResourceKey<T>)` | extension | behaviour | behaviour | behaviour | 10 | registry_entry |
| `IHolderLookupProviderExtension.holderOrThrow(ResourceKey<T>)` | extension | behaviour | behaviour | behaviour | 10 | registry_entry |
| `IHolderSetExtension.addInvalidationListener(Runnable)` | extension | behaviour | behaviour | none | 9 | tags_changed,tags_updated |
| `IRegistryExtension.addAlias(Identifier, Identifier)` | extension | behaviour | behaviour | none | 2 | add_registry_alias |
| `IRegistryExtension.addCallback(Class<C>, C)` | extension | behaviour | behaviour | dispatch | 68 | registry_entry_sealed,registry_baked,registry_cleared |
| `IRegistryExtension.addCallback(RegistryCallback<T>)` | extension | behaviour | behaviour | dispatch | 34 | registry_entry_sealed |
| `IRegistryExtension.containsValue(T)` | extension | behaviour | behaviour | behaviour | 10 | registry_entry |
| `IRegistryExtension.getDataMap(DataMapType<T, A>)` | extension | behaviour | behaviour | dispatch | 12 | data_map_value,data_map_entries |
| `IRegistryExtension.getId(Identifier)` | extension | behaviour | behaviour | behaviour | 2 | registry_protocol_id |
| `IRegistryExtension.getId(ResourceKey<T>)` | extension | behaviour | behaviour | behaviour | 2 | registry_protocol_id |
| `IRegistryExtension.getKeyOrNull(T)` | extension | behaviour | behaviour | behaviour | 5352 | id |
| `IRegistryExtension.getMaxId()` | extension | behaviour | behaviour | behaviour | 27 | registry_entries,registry_protocol_id |
| `IRegistryExtension.resolve(Identifier)` | extension | behaviour | behaviour | behaviour | 10 | registry_entry |
| `IRegistryExtension.resolve(ResourceKey<T>)` | extension | behaviour | behaviour | behaviour | 10 | registry_entry |
| `InitializeClientRegistriesEvent` | event | behaviour | behaviour | none | 5 | declare_mod_registry |
| `ModelEvent.RegisterLoaders` | event | behaviour | behaviour | none | 2 | register_model_loaders |
| `ModifyRegistriesEvent` | event | behaviour | behaviour | none | 2 | add_registry_alias |
| `NewDatapackRegistryEvent` | event | behaviour | behaviour | none | 14 | declare_datapack_registry |
| `RegisterBlockModelsEvent` | event | behaviour | behaviour | none | 2 | register_model_loaders |
| `RegisterBlockStateModels` | event | behaviour | behaviour | none | 2 | register_block_state_models |
| `RegisterCustomEnvironmentEffectRendererEvent` | event | behaviour | behaviour | none | 2 | register_environment_effect_renderers,render_environment_effect |
| `RegisterEntitySpectatorShadersEvent` | event | behaviour | behaviour | none | 1 | register_entity_spectator_shaders |
| `RegisterFeatureRenderersEvent` | event | behaviour | behaviour | none | 2 | register_feature_renderers,render_features |
| `RegisterGameTestsEvent` | event | behaviour | behaviour | behaviour | 3 | register_game_tests |
| `RegisterGuiLayersEvent` | event | behaviour | behaviour | dispatch | 24 | register_gui_layers |
| `RegisterItemModelsEvent` | event | behaviour | behaviour | none | 3 | register_item_models |
| `RegisterKeyMappingsEvent` | event | behaviour | behaviour | dispatch | 4 | register_key_mapping |
| `RegisterPictureInPictureRenderersEvent` | event | behaviour | behaviour | none | 4 | register_picture_in_picture_renderers,render_picture_in_picture |
| `RegisterPresetEditorsEvent` | event | behaviour | behaviour | none | 2 | register_preset_editors |
| `RegisterSpriteSourcesEvent` | event | behaviour | behaviour | none | 2 | register_sprite_sources |
| `RegisterTextureAtlasesEvent` | event | behaviour | behaviour | none | 2 | register_texture_atlases |
| `RegisterTicketControllersEvent` | event | behaviour | behaviour | behaviour | 18 | register_ticket_controller |
| `RegisterTooltipAppendersEvent` | event | behaviour | behaviour | none | 2 | register_tooltip_appender |

### lifecycle

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `AddClientReloadListenersEvent` | event | behaviour | behaviour | none | 10 | add_client_reload_listeners |
| `AddPackFindersEvent` | event | behaviour | behaviour | behaviour | 46 | data_pack_files,add_pack_finders |
| `AddServerReloadListenersEvent` | event | behaviour | behaviour | behaviour | 10 | add_server_reload_listeners |
| `LevelEvent.Load` | event | behaviour | behaviour | behaviour | 54 | level_load,client_level_load |
| `LevelEvent.Save` | event | behaviour | behaviour | none | 3 | level_save |
| `LevelEvent.Unload` | event | behaviour | behaviour | behaviour | 30 | level_unload,client_level_unload |
| `Load phases (construct, common setup, load complete, IMC)` | system | behaviour | behaviour | none | 4 | load_phase|common_setup|load_complete|imc|first_server_reload |
| `ServerTickEvent.Post` | event | behaviour | behaviour | behaviour | 49 | server_tick |
| `ServerTickEvent.Pre` | event | behaviour | behaviour | behaviour | 49 | server_tick |
| `TagsUpdatedEvent` | event | behaviour | behaviour | none | 8 | tags_updated |
| `TagsUpdatedEvent.ClientPacketReceived` | event | behaviour | behaviour | none | 8 | tags_updated |
| `TagsUpdatedEvent.ServerDataLoad` | event | behaviour | behaviour | none | 8 | tags_updated |

### client rendering

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ClientChatEvent` | event | none | none | none | 0 | client_chat |
| `ClientPlayerChangeGameTypeEvent` | event | none | none | none | 0 | client_player_change_game_type |
| `ClientPlayerNetworkEvent.Clone` | event | none | none | none | 0 | client_player_clone |
| `ClientPlayerNetworkEvent.LoggingIn` | event | none | none | none | 0 | client_player_logging_in |
| `ClientPlayerNetworkEvent.LoggingOut` | event | none | none | none | 0 | client_player_logging_out,client_disconnecting |
| `ConfigureMainRenderTargetEvent` | event | none | none | none | 0 | configure_main_render_target |
| `IKeyMappingExtension.getDefaultKeyModifier()` | extension | none | none | none | 0 | default_modifiers |
| `IKeyMappingExtension.setToDefault()` | extension | none | none | none | 0 | set_keybind |
| `RenderArmEvent` | event | none | none | none | 0 | render_arm |
| `RenderItemInFrameEvent` | event | none | none | none | 0 | render_item_in_frame |
| `RenderNameTagEvent.CanRender` | event | none | none | none | 0 | render_name_tag |
| `RenderNameTagEvent.DoRender` | event | none | none | none | 0 | render_name_tag |
| `ScreenEvent.Preedit.Post` | event | none | none | none | 0 | screen_preedit_post |
| `CalculateDetachedCameraDistanceEvent` | event | dispatch | dispatch | dispatch | 11 | camera_distance |
| `ClientInformationUpdatedEvent` | event | dispatch | dispatch | dispatch | 30 | client_information_updated |
| `ClientPauseChangeEvent.Post` | event | dispatch | none | dispatch | 23 | client_pause_change_post |
| `ClientPauseChangeEvent.Pre` | event | dispatch | none | dispatch | 23 | client_pause_change_pre |
| `ClientStartedEvent` | event | dispatch | dispatch | dispatch | 18 | client_started |
| `IKeyMappingExtension.hasKeyModifierConflict(KeyMapping)` | extension | dispatch | dispatch | none | 2 | has_key_modifier_conflict,has_key_modifier_conflict |
| `IRenderStateExtension.getRenderData(ContextKey<T>)` | extension | dispatch | dispatch | none | 2 | get_key,get_key |
| `IRenderStateExtension.getRenderDataOrDefault(ContextKey<T>, T)` | extension | dispatch | dispatch | none | 2 | get_key_or,get_key_or |
| `IRenderStateExtension.getRenderDataOrThrow(ContextKey<T>)` | extension | dispatch | dispatch | none | 2 | get_key_or_throw,get_key_or_throw |
| `RenderLevelStageEvent.AfterLevel` | event | dispatch | dispatch | dispatch | 95 | world_drawn |
| `AddAttributeTooltipsEvent` | event | behaviour | behaviour | none | 4 | add_attribute_tooltips |
| `Block entity renderers` | system | behaviour | behaviour | none | 71 | block_entity_render|block_entity_draw |
| `Client extensions: armour (layer tint, texture, dye)` | system | behaviour | behaviour | behaviour | 5 | armor_layer|armor_tint |
| `Client extensions: blocks (hit and break particles, sounds)` | system | behaviour | behaviour | behaviour | 10 | hit_effects|break_particles|destroy_effects|hit_sound|break_sound |
| `Client extensions: items (arm pose, bob, spread, scope, first-person overlay, hand transform, font)` | system | behaviour | behaviour | behaviour | 44 | arm_pose|bob_as_entity|spread_as_entity|scope_overlay|first_person|han |
| `ClientChatReceivedEvent` | event | behaviour | behaviour | dispatch | 2 | client_chat_received |
| `ClientChatReceivedEvent.Player` | event | behaviour | behaviour | dispatch | 2 | client_chat_received |
| `ClientChatReceivedEvent.System` | event | behaviour | behaviour | dispatch | 2 | client_chat_received |
| `ClientResourceLoadFinishedEvent` | event | behaviour | behaviour | none | 6 | client_resources_reloaded |
| `ClientStoppedEvent` | event | behaviour | behaviour | none | 1 | client_stopped |
| `ClientStoppingEvent` | event | behaviour | behaviour | none | 5 | client_stopping |
| `ClientTickEvent.Post` | event | behaviour | behaviour | dispatch | 19 | client_tick_post |
| `ClientTickEvent.Pre` | event | behaviour | behaviour | behaviour | 22 | client_tick_pre |
| `CustomizeGuiOverlayEvent.Chat` | event | behaviour | behaviour | dispatch | 4 | customize_chat_overlay |
| `EffectParticleModificationEvent` | event | behaviour | none | behaviour | 29 | effect_particle_modification |
| `Entity renderers and layers` | system | behaviour | behaviour | dispatch | 52 | entity_render |
| `EntityRenderersEvent.CreateSkullModels` | event | behaviour | behaviour | none | 1 | create_skull_models |
| `ExtractBlockScreenEffectEvent` | event | behaviour | behaviour | none | 4 | extract_block_screen_effect |
| `ExtractLevelRenderStateEvent` | event | behaviour | behaviour | none | 1 | extract_level_render_state |
| `GUI layers` | system | behaviour | behaviour | none | 4 | gui_layer |
| `GatherEffectScreenTooltipsEvent` | event | behaviour | behaviour | none | 5 | gather_effect_screen_tooltips |
| `GatherSkippedAttributeTooltipsEvent` | event | behaviour | behaviour | none | 4 | gather_skipped_attribute_tooltips |
| `IBlockEntityRendererExtension.getRenderBoundingBox(T)` | extension | behaviour | behaviour | behaviour | 35 | block_entity_render_bounding_box |
| `IClientBlockExtensions.addDestroyEffects(BlockState, Level, BlockPos, ParticleEngine)` | extension | behaviour | behaviour | behaviour | 2 | add_destroy_effects |
| `IClientBlockExtensions.addHitEffects(BlockState, Level, BlockPos, Direction, ParticleEngine)` | extension | behaviour | behaviour | behaviour | 2 | add_hit_effects |
| `IClientBlockExtensions.collectDynamicTintValues(BlockState, BlockAndTintGetter, BlockPos, IntList)` | extension | behaviour | behaviour | behaviour | 3029 | collect_dynamic_tint_values,block_dynamic_tint_values,collect_dynamic_ |
| `IClientBlockExtensions.getFogColor(BlockState, LevelReader, BlockPos, Entity, Vector3d, float)` | extension | behaviour | behaviour | none | 5 | block_fog_color |
| `IClientBlockExtensions.playBreakSound(BlockState, Level, BlockPos)` | extension | behaviour | behaviour | behaviour | 26 | play_break_sound |
| `IClientBlockExtensions.playHitSound(BlockState, Level, BlockPos, Direction, SoundManager)` | extension | behaviour | behaviour | dispatch | 2 | play_hit_sound |
| `IClientCommonPacketListenerExtension.disconnect(Component)` | extension | behaviour | behaviour | behaviour | 147 | disconnect |
| `IClientCommonPacketListenerExtension.send(CustomPacketPayload)` | extension | behaviour | none | behaviour | 2 | send_payload_to_server |
| `IClientFluidTypeExtensions.extractOverlay(Minecraft, LocalPlayer, PlayerRenderState, BlockPos, float)` | extension | behaviour | behaviour | none | 11 | extract_block_screen_effect,block_screen_effect_draw |
| `IClientFluidTypeExtensions.getRenderOverlayTexture(Minecraft)` | extension | behaviour | behaviour | behaviour | 14 | screen_overlay |
| `IClientFluidTypeExtensions.modifyFogColor(Camera, float, ClientLevel, int, float, Vector4f)` | extension | behaviour | none | behaviour | 2 | compute_fog_color |
| `IClientFluidTypeExtensions.modifyFogRender(Camera, FogEnvironment, float, float, FogData)` | extension | behaviour | none | behaviour | 3 | render_fog |
| `IClientItemExtensions.applyForgeHandTransform(PoseStack, PlayerRenderState, HumanoidArm, ItemStack, float, float, float)` | extension | behaviour | behaviour | none | 5 | apply_hand_transform |
| `IClientItemExtensions.getArmPose(LivingEntity, InteractionHand, ItemStack)` | extension | behaviour | behaviour | none | 6 | get_arm_pose,arm_pose_transform |
| `IClientItemExtensions.getArmorLayerTintColor(ItemStack, EquipmentClientInfo.Layer, int, int)` | extension | behaviour | behaviour | behaviour | 21 | armor_layer_tint |
| `IClientItemExtensions.getArmorTexture(ItemStack, EquipmentClientInfo.LayerType, EquipmentClientInfo.Layer, Identifier)` | extension | behaviour | behaviour | behaviour | 21 | armor_layer_texture |
| `IClientItemExtensions.getDefaultDyeColor(ItemStack)` | extension | behaviour | behaviour | behaviour | 21 | armor_layer_tint |
| `IClientItemExtensions.getFont(ItemStack, IClientItemExtensions.FontContext)` | extension | behaviour | behaviour | dispatch | 20 | item_font |
| `IClientItemExtensions.getGenericArmorModel(ItemStack, EquipmentClientInfo.LayerType, Model)` | extension | behaviour | behaviour | dispatch | 21 | armor_model_submit |
| `IClientItemExtensions.getHumanoidArmorModel(ItemStack, EquipmentClientInfo.LayerType, Model)` | extension | behaviour | behaviour | dispatch | 21 | armor_model_submit |
| `IClientItemExtensions.getScopeOverlayTexture(ItemStack)` | extension | behaviour | behaviour | none | 1 | scope_overlay_texture |
| `IClientItemExtensions.renderFirstPersonOverlay(ItemStack, EquipmentSlot, Player, GuiGraphicsExtractor, DeltaTracker)` | extension | behaviour | behaviour | none | 1 | first_person_overlay |
| `IClientItemExtensions.setupModelAnimations(LivingEntity, ItemStack, EquipmentSlot, Model, float, float, float, float, float, float)` | extension | behaviour | behaviour | dispatch | 21 | armor_model_submit |
| `IClientItemExtensions.shouldBobAsEntity(ItemStack)` | extension | behaviour | behaviour | behaviour | 2 | should_bob_as_entity |
| `IClientItemExtensions.shouldSpreadAsEntity(ItemStack)` | extension | behaviour | behaviour | behaviour | 2 | should_spread_as_entity |
| `IClientMobEffectExtensions.extractHudIcon(MobEffectInstance, Hud, GuiGraphicsExtractor, int, int, int, int, int)` | extension | behaviour | behaviour | behaviour | 2 | effect_hud_icon |
| `IClientMobEffectExtensions.extractInventoryIcon(MobEffectInstance, AbstractContainerScreen<?>, GuiGraphicsExtractor, int, int, int, int, int)` | extension | behaviour | behaviour | none | 2 | effect_inventory_icon |
| `IClientMobEffectExtensions.extractInventoryText(MobEffectInstance, AbstractContainerScreen<?>, GuiGraphicsExtractor, int, int, int, int)` | extension | behaviour | behaviour | none | 2 | effect_inventory_text |
| `IClientMobEffectExtensions.isVisibleInGui(MobEffectInstance)` | extension | behaviour | behaviour | behaviour | 3 | hidden_in_hud |
| `IClientMobEffectExtensions.isVisibleInInventory(MobEffectInstance)` | extension | behaviour | behaviour | behaviour | 3 | hidden_in_inventory |
| `IClientPacketListenerExtension.getSessionData()` | extension | behaviour | behaviour | none | 3 | client_session_set,client_session_get,client_session_remove |
| `IFontExtension.ellipsize(FormattedText, int)` | extension | behaviour | behaviour | none | 1 | text_ellipsize |
| `IItemPropertiesExtensions.component(Supplier<? extends DataComponentType<T>>, T)` | extension | behaviour | behaviour | behaviour | 958 | components |
| `IKeyMappingExtension.getDisplayName()` | extension | behaviour | behaviour | behaviour | 682 | label |
| `IKeyMappingExtension.getKey()` | extension | behaviour | behaviour | behaviour | 989 | key |
| `IKeyMappingExtension.getKeyConflictContext()` | extension | behaviour | behaviour | behaviour | 66 | context |
| `IKeyMappingExtension.getKeyModifier()` | extension | behaviour | behaviour | behaviour | 100 | modifiers,modifiers |
| `IKeyMappingExtension.isActiveAndMatches(InputConstants.Key)` | extension | behaviour | behaviour | behaviour | 467 | key_active_and_matches,mod_id |
| `IKeyMappingExtension.isConflictContextAndModifierActive()` | extension | behaviour | behaviour | behaviour | 467 | key_active,mod_id |
| `IKeyMappingExtension.setKeyConflictContext(IKeyConflictContext)` | extension | behaviour | behaviour | behaviour | 533 | context,set_key_context,mod_id |
| `IKeyMappingExtension.setKeyModifierAndCode(KeyModifier, InputConstants.Key)` | extension | behaviour | behaviour | behaviour | 50 | set_keybind,modifiers |
| `IMinecraftApiExtension.server()` | extension | behaviour | behaviour | none | 5 | call_with_server,rpc_method,call_with_server |
| `IMinecraftExtension.getLocale()` | extension | behaviour | none | behaviour | 1 | client_language |
| `IMinecraftServerExtension.getSessionData()` | extension | behaviour | behaviour | behaviour | 21 | Level |
| `IRenderStateExtension.setRenderData(ContextKey<T>, T)` | extension | behaviour | behaviour | none | 178 | set_key,set_key |
| `InputEvent.InteractionKeyMappingTriggered` | event | behaviour | behaviour | behaviour | 58 | interaction_key_mapping_triggered,key_mapping_pre |
| `Item decorations and tooltips` | system | behaviour | behaviour | behaviour | 116 | item_decoration|tooltip |
| `ItemTooltipEvent` | event | behaviour | behaviour | behaviour | 998 | tooltip,item_tooltip |
| `Map decoration renderers` | system | behaviour | behaviour | none | 8 | map_decoration |
| `ModelEvent.BakingCompleted` | event | behaviour | behaviour | none | 4 | model_baking_completed |
| `ModelEvent.RegisterStandalone` | event | behaviour | dispatch | behaviour | 5 | standalone_models |
| `Models (loaders, standalone, baking result)` | system | behaviour | behaviour | behaviour | 18 | model_loader|standalone_model|bake_model|baking |
| `Particles (providers, groups)` | system | behaviour | behaviour | none | 2 | particle_provider|particle_group |
| `RegisterClientTooltipComponentFactoriesEvent` | event | behaviour | behaviour | none | 3 | tooltip_component,tooltip_component_draw |
| `RegisterColorHandlersEvent.ItemTintSources` | event | behaviour | behaviour | none | 14 | item_tint_source,register_item_tint_sources |
| `RegisterConditionalItemModelPropertyEvent` | event | behaviour | behaviour | behaviour | 11 | item_model_property |
| `RegisterDebugRenderersEvent` | event | behaviour | behaviour | none | 12 | debug_renderer_draw,register_debug_renderers |
| `RegisterDimensionTransitionScreenEvent` | event | behaviour | behaviour | none | 5 | dimension_transition_screen_draw,register_dimension_transition_screen |
| `RegisterMapDecorationRenderersEvent` | event | behaviour | behaviour | none | 1 | map_decoration_draw |
| `RegisterRangeSelectItemModelPropertyEvent` | event | behaviour | behaviour | none | 10 | item_model_range_property,register_range_select_item_model_property |
| `RegisterRenderStateModifiersEvent` | event | behaviour | behaviour | none | 1 | extract_entity_render_state |
| `RegisterSelectItemModelPropertyEvent` | event | behaviour | behaviour | none | 10 | item_model_select_property,register_select_item_model_property |
| `Render pipelines and shaders` | system | behaviour | behaviour | none | 4 | render_pipeline|shader_param |
| `RenderFrameEvent.Post` | event | behaviour | behaviour | behaviour | 7 | render_frame_post |
| `RenderFrameEvent.Pre` | event | behaviour | behaviour | behaviour | 9 | render_frame_pre |
| `RenderGuiEvent.Post` | event | behaviour | behaviour | dispatch | 29 | gui_render_post,render_gui_post |
| `RenderGuiEvent.Pre` | event | behaviour | behaviour | behaviour | 38 | render_gui_pre |
| `RenderGuiLayerEvent.Post` | event | behaviour | behaviour | dispatch | 27 | gui_layer_post,gui_layer_draw |
| `RenderGuiLayerEvent.Pre` | event | behaviour | behaviour | behaviour | 59 | health_hud,gui_layer_pre,gui_layer_draw |
| `RenderHandEvent` | event | behaviour | behaviour | none | 99 | render_hand,hand_drawn |
| `RenderLevelStageEvent.AfterOpaqueBlocks` | event | behaviour | behaviour | behaviour | 77 | render_level_stage |
| `RenderLevelStageEvent.AfterOpaqueFeatures` | event | behaviour | behaviour | behaviour | 77 | render_level_stage |
| `RenderLevelStageEvent.AfterSky` | event | behaviour | behaviour | behaviour | 77 | render_level_stage |
| `RenderLevelStageEvent.AfterTranslucentBlocks` | event | behaviour | behaviour | behaviour | 77 | render_level_stage |
| `RenderLevelStageEvent.AfterTranslucentFeatures` | event | behaviour | behaviour | behaviour | 77 | render_level_stage |
| `RenderLevelStageEvent.AfterTranslucentParticles` | event | behaviour | behaviour | behaviour | 77 | render_level_stage |
| `RenderLevelStageEvent.AfterWeather` | event | behaviour | behaviour | behaviour | 77 | render_level_stage |
| `RenderLevelStageEvent.OitTranslucent` | event | behaviour | behaviour | behaviour | 77 | render_level_stage |
| `RenderTooltipEvent.GatherComponents` | event | behaviour | behaviour | none | 15 | render_tooltip_gather_components |
| `RenderTooltipEvent.Pre` | event | behaviour | behaviour | dispatch | 15 | render_tooltip_pre |
| `RenderTooltipEvent.Texture` | event | behaviour | behaviour | dispatch | 2 | render_tooltip_texture |
| `ScreenEvent.CharacterTyped.Post` | event | behaviour | none | behaviour | 11 | screen_char_typed_post |
| `ScreenEvent.CharacterTyped.Pre` | event | behaviour | behaviour | behaviour | 13 | screen_char_typed_pre |
| `ScreenEvent.Closing` | event | behaviour | behaviour | none | 20 | screen_closing |
| `ScreenEvent.Init.Post` | event | behaviour | behaviour | none | 20 | screen_init_post |
| `ScreenEvent.Init.Pre` | event | behaviour | behaviour | none | 20 | screen_init_pre |
| `ScreenEvent.KeyPressed.Post` | event | behaviour | none | behaviour | 11 | screen_key_pressed_post |
| `ScreenEvent.KeyPressed.Pre` | event | behaviour | behaviour | behaviour | 17 | screen_key_pressed_pre |
| `ScreenEvent.KeyReleased.Post` | event | behaviour | none | behaviour | 11 | screen_key_released_post |
| `ScreenEvent.KeyReleased.Pre` | event | behaviour | behaviour | behaviour | 12 | screen_key_released_pre |
| `ScreenEvent.MouseButtonPressed.Post` | event | behaviour | none | behaviour | 11 | screen_mouse_button_pressed_post |
| `ScreenEvent.MouseButtonPressed.Pre` | event | behaviour | behaviour | behaviour | 25 | screen_mouse_button_pressed_pre |
| `ScreenEvent.MouseButtonReleased.Post` | event | behaviour | none | behaviour | 11 | screen_mouse_button_released_post |
| `ScreenEvent.MouseButtonReleased.Pre` | event | behaviour | behaviour | dispatch | 24 | screen_mouse_button_released_pre |
| `ScreenEvent.MouseDragged.Post` | event | behaviour | behaviour | behaviour | 12 | screen_mouse_dragged_post |
| `ScreenEvent.MouseDragged.Pre` | event | behaviour | behaviour | dispatch | 12 | screen_mouse_dragged_pre |
| `ScreenEvent.MouseScrolled.Post` | event | behaviour | behaviour | behaviour | 12 | screen_mouse_scrolled_post |
| `ScreenEvent.MouseScrolled.Pre` | event | behaviour | behaviour | dispatch | 24 | screen_mouse_scrolled_pre |
| `ScreenEvent.Opening` | event | behaviour | behaviour | behaviour | 35 | screen_opening |
| `ScreenEvent.Preedit.Pre` | event | behaviour | behaviour | none | 1 | screen_preedit_pre |
| `ScreenEvent.Render.Background` | event | behaviour | behaviour | behaviour | 16 | screen_render_background |
| `ScreenEvent.Render.Foreground` | event | behaviour | behaviour | behaviour | 16 | screen_render_foreground |
| `ScreenEvent.Render.Post` | event | behaviour | behaviour | behaviour | 19 | screen_render_post |
| `ScreenEvent.Render.Pre` | event | behaviour | behaviour | behaviour | 21 | screen_render_pre,screen_transparent_background |
| `ScreenshotEvent` | event | behaviour | behaviour | behaviour | 54 | screenshot |
| `TextureAtlasStitchedEvent` | event | behaviour | behaviour | none | 8 | texture_atlas_stitched |
| `ViewportEvent.ComputeCameraAngles` | event | behaviour | behaviour | dispatch | 37 | camera_shake,camera_pose,camera_roll |
| `ViewportEvent.ComputeFogColor` | event | behaviour | none | behaviour | 2 | compute_fog_color |
| `ViewportEvent.RenderFog` | event | behaviour | none | behaviour | 3 | render_fog |
| ``ModelData` (dynamic block models)` | system | behaviour | behaviour | behaviour | 19 | model_data |

### players

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `IPlayerListExtension.broadcast(Player, double, double, double, double, ResourceKey<Level>, CustomPacketPayload)` | extension | none | none | none | 0 | send_near |
| `IPlayerListExtension.broadcast(double, double, double, double, ResourceKey<Level>, CustomPacketPayload)` | extension | none | none | none | 0 | send_near |
| `IPlayerListExtension.broadcastAll(CustomPacketPayload)` | extension | none | none | none | 0 | send_to_all |
| `PlayerEnchantItemEvent` | event | none | none | none | 0 | player_enchant_item |
| `PlayerEvent.ItemSmithedEvent` | event | none | none | none | 0 | player_item_smithed |
| `PlayerFlyableFallEvent` | event | none | none | none | 0 | player_flyable_fall |
| `AdvancementEvent.AdvancementEarnEvent` | event | dispatch | none | dispatch | 14 | player_advancement_done |
| `CalculatePlayerTurnEvent` | event | dispatch | dispatch | none | 1 | calculate_player_turn |
| `CanPlayerSleepEvent` | event | dispatch | none | dispatch | 23 | can_player_sleep |
| `MobEffectEvent.Expired` | event | dispatch | dispatch | dispatch | 18 | mob_effect_expired |
| `PlayerDestroyItemEvent` | event | dispatch | dispatch | dispatch | 30 | player_destroy_item |
| `PlayerEvent.BreakSpeed` | event | dispatch | dispatch | none | 1 | player_break_speed |
| `PlayerEvent.LoadFromFile` | event | dispatch | none | dispatch | 29 | player_load_from_file |
| `PlayerEvent.StartTracking` | event | dispatch | none | dispatch | 31 | player_start_tracking |
| `PlayerEvent.StopTracking` | event | dispatch | none | dispatch | 31 | player_stop_tracking |
| `PlayerEvent.TabListNameFormat` | event | dispatch | none | dispatch | 1 | player_tab_list_name_format |
| `PlayerSpawnPhantomsEvent` | event | dispatch | dispatch | dispatch | 4 | player_spawn_phantoms |
| `AdvancementEvent.AdvancementProgressEvent` | event | behaviour | none | behaviour | 31 | player_advancement_progress |
| `CanContinueSleepingEvent` | event | behaviour | behaviour | behaviour | 38 | can_continue_sleeping |
| `EntityTeleportEvent.SpreadPlayersCommand` | event | behaviour | none | behaviour | 5 | spread_players_teleport |
| `ExplosionEvent.Detonate` | event | behaviour | behaviour | behaviour | 55 | explosion_detonate |
| `ExplosionEvent.Start` | event | behaviour | behaviour | behaviour | 48 | explosion_start |
| `ExplosionKnockbackEvent` | event | behaviour | behaviour | behaviour | 56 | explosion_knockback |
| `Fake players` | system | behaviour | behaviour | behaviour | 18 | fake_player|fake_action |
| `IPlayerExtension.isCloseEnough(Entity, double)` | extension | behaviour | behaviour | behaviour | 3583 | player_within_entity_reach,player,entity |
| `IPlayerExtension.isFakePlayer()` | extension | behaviour | behaviour | behaviour | 961 | player_is_fake,player |
| `IPlayerExtension.mayFly()` | extension | behaviour | behaviour | behaviour | 852 | player_may_fly,player |
| `IPlayerExtension.openMenu(MenuProvider, BlockPos)` | extension | behaviour | behaviour | behaviour | 518 | player_open_mod_menu,players,player_open_menu |
| `IPlayerExtension.openMenu(MenuProvider, Consumer<RegistryFriendlyByteBuf>)` | extension | behaviour | none | behaviour | 27 | player_open_mod_menu,menu_extra_data |
| `IPlayerListExtension.broadcastAll(CustomPacketPayload, ResourceKey<Level>)` | extension | behaviour | behaviour | behaviour | 8 | send_in_level |
| `ItemExpireEvent` | event | behaviour | behaviour | none | 6 | item_expire |
| `LivingDeathEvent` | event | behaviour | behaviour | behaviour | 236 | player_died,mob_killed,mob_died,living_death |
| `LivingExperienceDropEvent` | event | behaviour | dispatch | behaviour | 37 | living_experience_drop |
| `LivingSwapItemsEvent.Hands` | event | behaviour | behaviour | behaviour | 2 | player_swap_hands |
| `PlayerBrewedPotionEvent` | event | behaviour | behaviour | none | 1 | player_brewed_potion |
| `PlayerEvent.Clone` | event | behaviour | behaviour | behaviour | 3 | player_clone |
| `PlayerEvent.HarvestCheck` | event | behaviour | dispatch | behaviour | 2 | player_harvest_check |
| `PlayerEvent.NameFormat` | event | behaviour | behaviour | behaviour | 6 | player_name_format |
| `PlayerEvent.PlayerChangeGameModeEvent` | event | behaviour | behaviour | behaviour | 4 | player_game_mode_changed |
| `PlayerEvent.PlayerChangedDimensionEvent` | event | behaviour | none | behaviour | 3 | player_changed_dimension |
| `PlayerEvent.PlayerLoggedInEvent` | event | behaviour | behaviour | behaviour | 66 | player_logged_in |
| `PlayerEvent.PlayerLoggedOutEvent` | event | behaviour | behaviour | behaviour | 16 | player_logged_out |
| `PlayerEvent.PlayerRespawnEvent` | event | behaviour | none | behaviour | 1 | player_respawned |
| `PlayerEvent.SaveToFile` | event | behaviour | none | behaviour | 29 | player_save_to_file |
| `PlayerHeartTypeEvent` | event | behaviour | behaviour | dispatch | 12 | player_heart_type |
| `PlayerRespawnPositionEvent` | event | behaviour | none | behaviour | 3 | player_respawn_position |
| `PlayerSetSpawnEvent` | event | behaviour | behaviour | behaviour | 4 | player_set_spawn |
| `PlayerTickEvent.Post` | event | behaviour | behaviour | behaviour | 11 | player_tick_post |
| `PlayerTickEvent.Pre` | event | behaviour | behaviour | behaviour | 13 | player_tick_pre |
| `PlayerWakeUpEvent` | event | behaviour | behaviour | behaviour | 5 | player_bed_leave |
| `PlayerXpEvent.LevelChange` | event | behaviour | behaviour | behaviour | 27 | player_xp_level_change |
| `PlayerXpEvent.PickupXp` | event | behaviour | none | behaviour | 5 | pickup_xp |
| `PlayerXpEvent.XpChange` | event | behaviour | behaviour | behaviour | 28 | player_xp_change |
| `SleepFinishedTimeEvent` | event | behaviour | behaviour | none | 1 | sleep_finished_time |
| `StatAwardEvent` | event | behaviour | none | behaviour | 47 | player_stat_award |
| `XpOrbTargetingEvent` | event | behaviour | none | behaviour | 24 | xp_orb_targeting |

### living

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `AnimalTameEvent` | event | behaviour | behaviour | behaviour | 13 | animal_tame |
| `ArmorHurtEvent` | event | behaviour | behaviour | behaviour | 306 | armor_hurt |
| `BlockGrowFeatureEvent` | event | behaviour | behaviour | none | 23 | block_grow_feature |
| `BuildCreativeModeTabContentsEvent` | event | behaviour | behaviour | none | 1 | build_creative_mode_tab_contents |
| `Custom stats, game rules, creative tabs, sound events` | system | behaviour | behaviour | dispatch | 48 | custom_stat|game_rule|creative_tab|sound_event |
| `Entity attributes and spawn placements` | system | behaviour | behaviour | none | 1 | entity_attributes|spawn_placement |
| `EntityAttributeModificationEvent` | event | behaviour | behaviour | dispatch | 4 | modify_entity_attributes |
| `EntityJoinLevelEvent` | event | behaviour | behaviour | behaviour | 231 | mob_spawned,entity_join_level |
| `EntityMobGriefingEvent` | event | behaviour | none | behaviour | 38 | entity_mob_griefing |
| `FinalizeSpawnEvent` | event | behaviour | behaviour | behaviour | 93 | mob_spawned,finalize_spawn |
| `GetEquipmentDropChanceEvent` | event | behaviour | behaviour | none | 1 | get_equipment_drop_chance |
| `IAttributeExtension.getBaseId()` | extension | behaviour | behaviour | none | 1 | base_modifier |
| `IAttributeExtension.getDebugInfo(AttributeModifier, TooltipFlag)` | extension | behaviour | behaviour | none | 1 | attribute_modifier_format |
| `IAttributeExtension.getMergedStyle(boolean)` | extension | behaviour | behaviour | none | 1 | attribute_modifier_format |
| `IAttributeExtension.toBaseComponent(double, double, boolean, TooltipFlag)` | extension | behaviour | behaviour | none | 1 | attribute_modifier_format |
| `IAttributeExtension.toComponent(AttributeModifier, TooltipFlag)` | extension | behaviour | behaviour | none | 1 | attribute_modifier_format |
| `IAttributeExtension.toValueComponent(AttributeModifier.Operation, double, TooltipFlag)` | extension | behaviour | behaviour | none | 1 | attribute_modifier_format |
| `ILivingEntityExtension.canDrownInFluidType(type)` | extension | behaviour | behaviour | dispatch | 42 | can_drown,entity_can_drown_in_fluid,living_drown |
| `ILivingEntityExtension.canSwimInFluidType(type)` | extension | behaviour | behaviour | none | 29 | can_swim,entity_can_swim_in_fluid,can_swim_in_fluid |
| `ILivingEntityExtension.jumpInFluid(type)` | extension | behaviour | behaviour | none | 20 | entity_fluid_vertical,living_fluid_vertical |
| `ILivingEntityExtension.moveInFluid(type, movement, fallDistance)` | extension | behaviour | behaviour | none | 10 | entity_fluid_travel,living_fluid_travel |
| `ILivingEntityExtension.onDamageTaken(container)` | extension | behaviour | behaviour | none | 9 | on_damage_taken |
| `ILivingEntityExtension.sinkInFluid(type)` | extension | behaviour | behaviour | none | 9 | entity_fluid_vertical |
| `IMobEffectExtension.getSortOrder(MobEffectInstance)` | extension | behaviour | behaviour | none | 3 | effect_sort_order |
| `ItemAttributeModifierEvent` | event | behaviour | behaviour | behaviour | 42 | item_attribute_modifier |
| `LevelEvent.CreateSpawnPosition` | event | behaviour | behaviour | none | 1 | create_spawn_position |
| `LivingBreatheEvent` | event | behaviour | dispatch | behaviour | 10 | living_breathe |
| `LivingChangeTargetEvent` | event | behaviour | behaviour | behaviour | 307 | living_change_target |
| `LivingConversionEvent.Post` | event | behaviour | behaviour | behaviour | 38 | living_conversion_post |
| `LivingConversionEvent.Pre` | event | behaviour | behaviour | behaviour | 37 | living_conversion_pre |
| `LivingDamageEvent.Post` | event | behaviour | behaviour | behaviour | 58 | living_damage_post |
| `LivingDamageEvent.Pre` | event | behaviour | behaviour | behaviour | 18 | living_damage_pre |
| `LivingDestroyBlockEvent` | event | behaviour | behaviour | none | 2 | living_destroy_block |
| `LivingDrownEvent` | event | behaviour | behaviour | dispatch | 2 | living_drown |
| `LivingEntityUseItemEvent` | event | behaviour | behaviour | behaviour | 1745 | living_entity_use_item_finish,living_entity_use_item_start,living_enti |
| `LivingEntityUseItemEvent.Finish` | event | behaviour | behaviour | behaviour | 838 | living_entity_use_item_finish |
| `LivingEntityUseItemEvent.Start` | event | behaviour | behaviour | behaviour | 13 | living_entity_use_item_start |
| `LivingEntityUseItemEvent.Stop` | event | behaviour | behaviour | behaviour | 36 | living_entity_use_item_stop,release_using |
| `LivingEntityUseItemEvent.Tick` | event | behaviour | behaviour | behaviour | 858 | living_entity_use_item_tick,on_use_tick |
| `LivingEquipmentChangeEvent` | event | behaviour | behaviour | behaviour | 27 | living_equipment_change |
| `LivingEvent.LivingJumpEvent` | event | behaviour | behaviour | dispatch | 4 | living_jump |
| `LivingEvent.LivingVisibilityEvent` | event | behaviour | behaviour | behaviour | 258 | living_visibility |
| `LivingFallEvent` | event | behaviour | behaviour | behaviour | 46 | living_fall,fall_on |
| `LivingGetProjectileEvent` | event | behaviour | behaviour | none | 1 | living_get_projectile |
| `LivingHealEvent` | event | behaviour | behaviour | dispatch | 250 | living_heal |
| `LivingIncomingDamageEvent` | event | behaviour | behaviour | behaviour | 922 | living_incoming_damage |
| `LivingKnockBackEvent` | event | behaviour | behaviour | behaviour | 49 | living_knockback |
| `LivingShieldBlockEvent` | event | behaviour | behaviour | behaviour | 29 | living_shield_block |
| `LivingUseTotemEvent` | event | behaviour | behaviour | behaviour | 11 | living_use_totem |
| `MobDespawnEvent` | event | behaviour | behaviour | behaviour | 11 | mob_despawn |
| `MobEffectEvent.Added` | event | behaviour | behaviour | none | 3 | mob_effect_added,mob_effect_added_detail |
| `MobEffectEvent.Applicable` | event | behaviour | behaviour | none | 2 | mob_effect_applicable |
| `MobEffectEvent.Remove` | event | behaviour | behaviour | none | 1 | mob_effect_remove |
| `MobSpawnEvent.PositionCheck` | event | behaviour | none | behaviour | 8 | mob_spawn_position_check |
| `MobSpawnEvent.SpawnPlacementCheck` | event | behaviour | none | behaviour | 8 | mob_spawn_placement_check |
| `MobSplitEvent` | event | behaviour | none | behaviour | 11 | mob_split |
| `PotionBrewEvent.Post` | event | behaviour | behaviour | none | 2 | potion_brew_post |
| `PotionBrewEvent.Pre` | event | behaviour | behaviour | none | 2 | potion_brew_pre |
| `Recipes (custom types, serializers, ingredients)` | system | behaviour | behaviour | behaviour | 194 | recipe_serializer|crafting_recipe|recipe_kind|ingredient |
| `SpawnClusterSizeEvent` | event | behaviour | behaviour | behaviour | 34 | mob_spawn_cluster_size |
| `TradeWithVillagerEvent` | event | behaviour | behaviour | none | 1 | trade_with_villager |
| `Villager trades, brewing, fuel` | system | behaviour | behaviour | behaviour | 80 | trade|brewing|fuel |

### entities

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `EntityTeleportEvent.EnderEntity` | event | dispatch | none | dispatch | 1 | ender_entity_teleport |
| `ArrowLooseEvent` | event | behaviour | behaviour | none | 2 | arrow_loose |
| `ArrowNockEvent` | event | behaviour | behaviour | dispatch | 2 | arrow_nock |
| `AttackEntityEvent` | event | behaviour | behaviour | behaviour | 5 | attack_entity,client_attack_target |
| `BabyEntitySpawnEvent` | event | behaviour | behaviour | behaviour | 37 | baby_entity_spawn |
| `BlockEvent.EntityMultiPlaceEvent` | event | behaviour | behaviour | behaviour | 95 | entity_place |
| `BlockEvent.EntityPlaceEvent` | event | behaviour | behaviour | behaviour | 95 | entity_place |
| `BlockEvent.PortalSpawnEvent` | event | behaviour | behaviour | behaviour | 34 | portal_spawn |
| `EnchantedEntityLootEvent` | event | behaviour | behaviour | behaviour | 7 | enchanted_entity_loot |
| `EntityEvent.EnteringSection` | event | behaviour | behaviour | none | 13 | entity_entering_section |
| `EntityEvent.EntityConstructing` | event | behaviour | behaviour | behaviour | 101 | entity_constructing |
| `EntityEvent.Size` | event | behaviour | behaviour | none | 5 | entity_size |
| `EntityInvulnerabilityCheckEvent` | event | behaviour | behaviour | behaviour | 17 | entity_invulnerability_check |
| `EntityLeaveLevelEvent` | event | behaviour | behaviour | behaviour | 57 | entity_leave_level |
| `EntityMountEvent` | event | behaviour | behaviour | behaviour | 81 | entity_mount |
| `EntityStruckByLightningEvent` | event | behaviour | behaviour | none | 19 | entity_struck_by_lightning |
| `EntityTeleportEvent` | event | behaviour | behaviour | behaviour | 27 | ender_entity_teleport,ender_pearl_teleport,item_consumption_teleport,s |
| `EntityTeleportEvent.EnderPearl` | event | behaviour | behaviour | behaviour | 5 | ender_pearl_teleport |
| `EntityTeleportEvent.ItemConsumption` | event | behaviour | behaviour | behaviour | 4 | item_consumption_teleport |
| `EntityTickEvent.Post` | event | behaviour | behaviour | behaviour | 46 | entity_tick_post |
| `EntityTickEvent.Pre` | event | behaviour | behaviour | dispatch | 58 | entity_tick_pre |
| `EntityTravelToDimensionEvent` | event | behaviour | behaviour | behaviour | 9 | entity_travel_to_dimension |
| `IAbstractBoatExtension.canBoatInFluid(FluidState)` | extension | behaviour | behaviour | behaviour | 33 | supports_boating,can_boat_in_fluid |
| `IAbstractBoatExtension.canBoatInFluid(FluidType)` | extension | behaviour | behaviour | behaviour | 33 | supports_boating,can_boat_in_fluid |
| `IEntityExtension.canBeRiddenUnderFluidType(type, rider)` | extension | behaviour | behaviour | behaviour | 5 | rider_under_fluid |
| `IEntityExtension.canFluidExtinguish(type)` | extension | behaviour | behaviour | none | 7 | can_extinguish |
| `IEntityExtension.canHydrateInFluidType(type)` | extension | behaviour | behaviour | none | 7 | can_hydrate |
| `IEntityExtension.canRiderInteract()` | extension | behaviour | behaviour | behaviour | 5 | rider_can_interact |
| `IEntityExtension.canStartSwimming()` | extension | behaviour | behaviour | none | 11 | can_start_swimming,can_swim_in_fluid |
| `IEntityExtension.canSwimInFluidType(type)` | extension | behaviour | behaviour | none | 18 | can_swim |
| `IEntityExtension.canTrample(level, state, pos, distance)` | extension | behaviour | behaviour | behaviour | 31 | entity_can_trample,farmland_trample |
| `IEntityExtension.captureDrops()` | extension | behaviour | behaviour | none | 2 | entity_capture_drops,entity_take_captured_drops |
| `IEntityExtension.captureDrops(collection)` | extension | behaviour | behaviour | none | 2 | entity_capture_drops,entity_take_captured_drops |
| `IEntityExtension.copyAttachmentsFrom(entity, wasDeath)` | extension | behaviour | behaviour | none | 9 | copy_attachments_from |
| `IEntityExtension.getBlockBounciness(pos, state)` | extension | behaviour | behaviour | behaviour | 857 | block_bounciness,bounce_restitution |
| `IEntityExtension.getClassification(includeVehicles)` | extension | behaviour | behaviour | none | 11 | classification,entity_classification |
| `IEntityExtension.getFirstEyeInFluidType()` | extension | behaviour | behaviour | none | 2 | entity_eye_fluid |
| `IEntityExtension.getFluidFallDistanceModifier(type)` | extension | behaviour | behaviour | none | 7 | fall_distance_modifier |
| `IEntityExtension.getFluidMotionScale(type)` | extension | behaviour | behaviour | dispatch | 30 | motion_scale,fluid_motion_scale,fluid_flow |
| `IEntityExtension.getFluidTypeHeight(type)` | extension | behaviour | behaviour | none | 2 | entity_fluid_heights |
| `IEntityExtension.getMaxHeightFluidType()` | extension | behaviour | behaviour | none | 2 | entity_fluid_heights |
| `IEntityExtension.getParts()` | extension | behaviour | behaviour | behaviour | 2801 | entity_parts,entity |
| `IEntityExtension.getPersistentData()` | extension | behaviour | none | behaviour | 52 | Entity |
| `IEntityExtension.getSoundFromFluidType(type, action)` | extension | behaviour | behaviour | behaviour | 39 | swim_sound,splash_sound |
| `IEntityExtension.isAddedToLevel()` | extension | behaviour | behaviour | behaviour | 276 | entity_added_to_level,entity_join_level,entity_leave_level |
| `IEntityExtension.isEyeInFluidType(type)` | extension | behaviour | behaviour | none | 2 | entity_eye_fluid |
| `IEntityExtension.isInFluidType()` | extension | behaviour | behaviour | none | 2 | entity_fluid_heights |
| `IEntityExtension.isInFluidType(predicate)` | extension | behaviour | behaviour | none | 2 | entity_fluid_heights |
| `IEntityExtension.isInFluidType(state)` | extension | behaviour | behaviour | none | 2 | entity_fluid_heights |
| `IEntityExtension.isInFluidType(type)` | extension | behaviour | behaviour | none | 2 | entity_fluid_heights |
| `IEntityExtension.isMultipartEntity()` | extension | behaviour | behaviour | behaviour | 2769 | entity_is_multipart,entity |
| `IEntityExtension.isPushedByFluid(type)` | extension | behaviour | behaviour | none | 8 | can_push_entity |
| `IEntityExtension.onAddedToLevel()` | extension | behaviour | behaviour | none | 2 | added_to_level |
| `IEntityExtension.onRemovedFromLevel()` | extension | behaviour | behaviour | none | 1 | removed_from_level |
| `IEntityExtension.sendPairingData(player, consumer)` | extension | behaviour | behaviour | none | 9 | send_payload,send_pairing_data |
| `IEntityExtension.shouldRiderSit()` | extension | behaviour | behaviour | behaviour | 5 | rider_sits |
| `LevelEvent.PotentialSpawns` | event | behaviour | none | behaviour | 7 | potential_spawns |
| `ModifyCustomSpawnersEvent` | event | behaviour | behaviour | none | 2 | modify_custom_spawners,custom_spawner_tick |
| `PlayLevelSoundEvent` | event | behaviour | behaviour | behaviour | 10 | play_level_sound_at_entity,play_level_sound_at_position |
| `PlayLevelSoundEvent.AtEntity` | event | behaviour | behaviour | behaviour | 5 | play_level_sound_at_entity |
| `PlayerInteractEvent.EntityInteract` | event | behaviour | behaviour | behaviour | 63 | entity_interact |
| `ProjectileImpactEvent` | event | behaviour | behaviour | dispatch | 41 | projectile_impact |

### items

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `EnchantmentLevelSetEvent` | event | none | none | none | 0 | enchantment_level_set |
| `InputEvent.MouseButton.Post` | event | none | none | none | 0 | mouse_button_post |
| `AnvilCraftEvent.Post` | event | dispatch | dispatch | dispatch | 33 | anvil_craft_post |
| `AnvilCraftEvent.Pre` | event | dispatch | dispatch | dispatch | 33 | anvil_craft_pre |
| `PlayerEvent.ItemCraftedEvent` | event | dispatch | dispatch | dispatch | 49 | item_crafted |
| `PlayerEvent.ItemSmeltedEvent` | event | dispatch | dispatch | dispatch | 48 | item_smelted |
| `AnvilUpdateEvent` | event | behaviour | behaviour | behaviour | 84 | anvil_update |
| `BlockEvent.BlockToolModificationEvent` | event | behaviour | behaviour | none | 45 | block_tool_modification |
| `EnchantedBlockLootEvent` | event | behaviour | behaviour | behaviour | 2 | enchanted_block_loot |
| `GetEnchantmentLevelEvent` | event | behaviour | behaviour | behaviour | 33 | get_enchantment_level,get_enchantment_level_for |
| `GrindstoneEvent.OnPlaceItem` | event | behaviour | behaviour | behaviour | 81 | grindstone_place |
| `GrindstoneEvent.OnTakeItem` | event | behaviour | behaviour | behaviour | 81 | grindstone_take |
| `IDispensibleContainerItemExtension.emptyContents(entity, level, pos, hitResult, container)` | extension | behaviour | behaviour | behaviour | 5 | empty_contents |
| `IItemExtension.applyEnchantments(stack, enchantments)` | extension | behaviour | behaviour | none | 11 | apply_enchantments |
| `IItemExtension.canBeHurtBy(stack, source)` | extension | behaviour | behaviour | none | 2 | can_be_hurt_by |
| `IItemExtension.canContinueUsing(stack, otherStack)` | extension | behaviour | behaviour | none | 6 | can_continue_using |
| `IItemExtension.canEquip(stack, slot, entity)` | extension | behaviour | behaviour | behaviour | 116 | can_equip |
| `IItemExtension.canFitInsideContainerItems(stack)` | extension | behaviour | behaviour | none | 1 | can_fit_inside_container_items |
| `IItemExtension.canGrindstoneRepair(stack)` | extension | behaviour | behaviour | behaviour | 912 | can_grindstone_repair |
| `IItemExtension.canPerformAction(instance, ability)` | extension | behaviour | behaviour | none | 52 | can_perform_action,block_tool_modification |
| `IItemExtension.canWalkOnPowderedSnow(stack, entity)` | extension | behaviour | behaviour | none | 12 | can_walk_on_powdered_snow |
| `IItemExtension.createEntity(level, entity, stack)` | extension | behaviour | behaviour | none | 1 | create_item_entity |
| `IItemExtension.damageItem(stack, amount, entity, onBreak)` | extension | behaviour | behaviour | behaviour | 18 | damage_item |
| `IItemExtension.doesSneakBypassUse(stack, level, pos, player)` | extension | behaviour | behaviour | none | 1 | does_sneak_bypass_use |
| `IItemExtension.getAllEnchantments(stack, lookup)` | extension | behaviour | behaviour | behaviour | 32 | get_enchantment_level |
| `IItemExtension.getCraftingRemainder(instance)` | extension | behaviour | behaviour | behaviour | 145 | crafting_remainder |
| `IItemExtension.getCreatorModId(registries, stack)` | extension | behaviour | behaviour | none | 2 | creator_mod_id,creator_mod_id |
| `IItemExtension.getDamage(stack)` | extension | behaviour | behaviour | behaviour | 581 | damage |
| `IItemExtension.getDefaultAttributeModifiers(stack)` | extension | behaviour | behaviour | behaviour | 80 | default_attribute_modifiers,item_attribute_modifier |
| `IItemExtension.getEnchantmentLevel(instance, enchantment)` | extension | behaviour | behaviour | behaviour | 33 | get_enchantment_level,get_enchantment_level_for |
| `IItemExtension.getEntityLifespan(stack, level)` | extension | behaviour | behaviour | none | 17 | item_lifespan,item_expire |
| `IItemExtension.getEquipSound(stack)` | extension | behaviour | behaviour | behaviour | 843 | get_equip_sound |
| `IItemExtension.getEquipmentSlot(stack)` | extension | behaviour | behaviour | behaviour | 41 | equippable_slot,equippable_slot,item_equippable_slot |
| `IItemExtension.getHighlightTip(stack, name)` | extension | behaviour | behaviour | behaviour | 845 | highlight_tip |
| `IItemExtension.getMaxDamage(stack)` | extension | behaviour | behaviour | behaviour | 2666 | stack_max_damage,max_damage,item |
| `IItemExtension.getMaxStackSize(stack)` | extension | behaviour | behaviour | behaviour | 2973 | stack_max_stack_size,max_stack_size,item |
| `IItemExtension.getSweepHitBox(stack, player, target)` | extension | behaviour | behaviour | none | 1 | sweep_hit_box |
| `IItemExtension.getXpRepairRatio(stack)` | extension | behaviour | behaviour | none | 11 | xp_repair_ratio |
| `IItemExtension.hasCustomEntity(stack)` | extension | behaviour | behaviour | none | 1 | create_item_entity |
| `IItemExtension.isCombineRepairable(stack)` | extension | behaviour | behaviour | none | 1 | is_combine_repairable |
| `IItemExtension.isDamageable(stack)` | extension | behaviour | behaviour | behaviour | 50 | damageable |
| `IItemExtension.isDamaged(stack)` | extension | behaviour | behaviour | behaviour | 590 | damage,damage_component |
| `IItemExtension.isGazeDisguise(stack, player, target)` | extension | behaviour | behaviour | none | 11 | is_gaze_disguise |
| `IItemExtension.isNotReplaceableByPickAction(stack, player, slot)` | extension | behaviour | behaviour | none | 11 | is_not_replaceable_by_pick_action |
| `IItemExtension.isPiglinCurrency(stack)` | extension | behaviour | behaviour | none | 4 | is_piglin_currency |
| `IItemExtension.isPrimaryItemFor(stack, enchantment)` | extension | behaviour | behaviour | none | 11 | is_primary_item_for |
| `IItemExtension.makesPiglinsNeutral(stack, entity)` | extension | behaviour | behaviour | behaviour | 5 | makes_piglins_neutral |
| `IItemExtension.onAnimalArmorTick(stack, level, mob)` | extension | behaviour | behaviour | none | 1 | animal_armor_tick |
| `IItemExtension.onDestroyed(itemEntity, source)` | extension | behaviour | behaviour | none | 4 | item_destroyed |
| `IItemExtension.onDroppedByPlayer(stack, player)` | extension | behaviour | behaviour | behaviour | 8 | on_dropped_by_player |
| `IItemExtension.onEntityItemUpdate(stack, itemEntity)` | extension | behaviour | behaviour | none | 3 | on_entity_item_update |
| `IItemExtension.onEntitySwing(stack, entity, hand)` | extension | behaviour | behaviour | behaviour | 8 | on_entity_swing |
| `IItemExtension.onGlideDamage(stack, entity, slot)` | extension | behaviour | behaviour | none | 1 | glide_damage |
| `IItemExtension.onItemUseFirst(stack, context)` | extension | behaviour | none | behaviour | 26 | on_item_use_first |
| `IItemExtension.onLeftClickEntity(stack, player, entity)` | extension | behaviour | behaviour | behaviour | 8 | on_left_click_entity |
| `IItemExtension.onStopUsing(stack, entity, timeLeft)` | extension | behaviour | behaviour | behaviour | 24 | on_stop_using,release_using |
| `IItemExtension.setDamage(stack, damage)` | extension | behaviour | behaviour | dispatch | 183 | set_damage |
| `IItemExtension.shouldCauseBlockBreakReset(oldStack, newStack)` | extension | behaviour | behaviour | behaviour | 844 | should_cause_block_break_reset |
| `IItemExtension.shouldCauseReequipAnimation(stack, oldStack, equipped)` | extension | behaviour | behaviour | behaviour | 849 | should_cause_reequip_animation,should_cause_reequip_animation_in_slot |
| `IItemExtension.supportsEnchantment(stack, enchantment)` | extension | behaviour | behaviour | none | 12 | supports_enchantment,enchantment_supports |
| `IItemStackExtension.canEquip(EquipmentSlot, LivingEntity)` | extension | behaviour | behaviour | behaviour | 116 | can_equip |
| `IItemStackExtension.canFitInsideContainerItems()` | extension | behaviour | behaviour | none | 1 | can_fit_inside_container_items |
| `IItemStackExtension.canGrindstoneRepair()` | extension | behaviour | behaviour | behaviour | 912 | can_grindstone_repair |
| `IItemStackExtension.canWalkOnPowderedSnow(LivingEntity)` | extension | behaviour | behaviour | none | 12 | can_walk_on_powdered_snow |
| `IItemStackExtension.doesSneakBypassUse(LevelReader, BlockPos, Player)` | extension | behaviour | behaviour | none | 1 | does_sneak_bypass_use |
| `IItemStackExtension.getAllEnchantments(HolderLookup.RegistryLookup<Enchantment>)` | extension | behaviour | behaviour | behaviour | 32 | get_enchantment_level |
| `IItemStackExtension.getAttributeModifiers()` | extension | behaviour | behaviour | behaviour | 80 | default_attribute_modifiers,item_attribute_modifier |
| `IItemStackExtension.getCapability(ItemCapability<T, C>, C)` | extension | behaviour | behaviour | behaviour | 2463 | capability,item |
| `IItemStackExtension.getCapability(ItemCapability<T, Void>)` | extension | behaviour | behaviour | behaviour | 144 | capability |
| `IItemStackExtension.getEntityLifespan(Level)` | extension | behaviour | behaviour | none | 11 | item_lifespan |
| `IItemStackExtension.getEquipmentSlot()` | extension | behaviour | behaviour | behaviour | 40 | equippable_slot,equippable_slot |
| `IItemStackExtension.getHighlightTip(Component)` | extension | behaviour | behaviour | behaviour | 845 | highlight_tip |
| `IItemStackExtension.getSweepHitBox(Player, Entity)` | extension | behaviour | behaviour | none | 1 | sweep_hit_box |
| `IItemStackExtension.getXpRepairRatio()` | extension | behaviour | behaviour | none | 11 | xp_repair_ratio |
| `IItemStackExtension.isCombineRepairable()` | extension | behaviour | behaviour | none | 1 | is_combine_repairable |
| `IItemStackExtension.isGazeDisguise(Player, LivingEntity)` | extension | behaviour | behaviour | none | 11 | is_gaze_disguise |
| `IItemStackExtension.isNotReplaceableByPickAction(Player, int)` | extension | behaviour | behaviour | none | 11 | is_not_replaceable_by_pick_action |
| `IItemStackExtension.isPiglinCurrency()` | extension | behaviour | behaviour | none | 4 | is_piglin_currency |
| `IItemStackExtension.isPrimaryItemFor(Holder<Enchantment>)` | extension | behaviour | behaviour | none | 11 | is_primary_item_for |
| `IItemStackExtension.makesPiglinsNeutral(LivingEntity)` | extension | behaviour | behaviour | behaviour | 5 | makes_piglins_neutral |
| `IItemStackExtension.onAnimalArmorTick(Level, Mob)` | extension | behaviour | behaviour | none | 1 | animal_armor_tick |
| `IItemStackExtension.onDestroyed(ItemEntity, DamageSource)` | extension | behaviour | behaviour | none | 4 | item_destroyed |
| `IItemStackExtension.onDroppedByPlayer(Player)` | extension | behaviour | behaviour | behaviour | 8 | on_dropped_by_player |
| `IItemStackExtension.onEntityItemUpdate(ItemEntity)` | extension | behaviour | behaviour | none | 3 | on_entity_item_update |
| `IItemStackExtension.onEntitySwing(LivingEntity, InteractionHand)` | extension | behaviour | behaviour | behaviour | 8 | on_entity_swing |
| `IItemStackExtension.onGlideDamage(LivingEntity, EquipmentSlot)` | extension | behaviour | behaviour | none | 1 | glide_damage |
| `IItemStackExtension.onItemUseFirst(UseOnContext)` | extension | behaviour | none | behaviour | 26 | on_item_use_first |
| `IItemStackExtension.onStopUsing(LivingEntity, int)` | extension | behaviour | behaviour | none | 1 | on_stop_using |
| `IItemStackExtension.shouldCauseBlockBreakReset(ItemStack)` | extension | behaviour | behaviour | behaviour | 844 | should_cause_block_break_reset |
| `IItemStackExtension.supportsEnchantment(Holder<Enchantment>)` | extension | behaviour | behaviour | none | 11 | supports_enchantment |
| `InputEvent.MouseButton.Pre` | event | behaviour | behaviour | behaviour | 839 | mouse_button_pre |
| `InputEvent.MouseScrollingEvent` | event | behaviour | behaviour | none | 22 | mouse_scrolling |
| `Item abilities` | system | behaviour | behaviour | none | 4 | item_abilit |
| `ItemEntityPickupEvent.Post` | event | behaviour | behaviour | behaviour | 5 | item_picked_up_post |
| `ItemEntityPickupEvent.Pre` | event | behaviour | behaviour | behaviour | 8 | item_picked_up |
| `ItemFishedEvent` | event | behaviour | behaviour | dispatch | 10 | item_fished |
| `ItemInstanceExtension.canPerformAction(ItemAbility)` | extension | behaviour | behaviour | none | 52 | can_perform_action,block_tool_modification |
| `ItemInstanceExtension.getCraftingRemainder()` | extension | behaviour | behaviour | behaviour | 145 | crafting_remainder |
| `ItemInstanceExtension.getEnchantmentLevel(Holder<Enchantment>)` | extension | behaviour | behaviour | behaviour | 33 | get_enchantment_level,get_enchantment_level_for |
| `ItemInstanceExtension.getTagEnchantments()` | extension | behaviour | behaviour | behaviour | 7760 | get,enchantments |
| `ItemStackedOnOtherEvent` | event | behaviour | behaviour | dispatch | 4 | item_stacked_on_other |
| `ItemTossEvent` | event | behaviour | behaviour | behaviour | 161 | item_toss |
| `PlayerInteractEvent.RightClickItem` | event | behaviour | behaviour | behaviour | 321 | use_item,right_click_item |
| `RegisterCapabilitiesEvent` | event | behaviour | behaviour | behaviour | 76 | block_capability,block_entity_capability |
| `RegisterItemDecorationsEvent` | event | behaviour | behaviour | behaviour | 18 | item_decorations |
| `UseItemOnBlockEvent` | event | behaviour | behaviour | behaviour | 979 | use_on,use_item_on_block |

### blocks

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `Hidden neighbour faces (`hidesNeighborFace`)` | system | none | none | none | 0 | hides_neighbo|hidden_neighbo |
| `IBlockExtension.hidesNeighborFace(level, pos, state, neighborState, direction)` | extension | none | none | none | 0 | register_face_hiders,register_face_hiding |
| `IBlockStateExtension.hidesNeighborFace(level, pos, state, neighborState, direction)` | extension | none | none | none | 0 | register_face_hiders,register_face_hiding |
| `BlockEvent.FarmlandTrampleEvent` | event | behaviour | behaviour | behaviour | 22 | farmland_trample |
| `BlockEvent.NeighborNotifyEvent` | event | behaviour | behaviour | none | 1 | neighbor_notify |
| `BlockItemExtension.onBlockPlacedBy(context, level, pos, state, placer, stack)` | extension | behaviour | behaviour | none | 1 | on_block_placed_by |
| `BonemealEvent` | event | behaviour | behaviour | behaviour | 85 | bonemeal |
| `BreakBlockEvent` | event | behaviour | behaviour | behaviour | 214 | break_block |
| `CropGrowEvent.Post` | event | behaviour | behaviour | none | 24 | crop_grow_post |
| `CropGrowEvent.Pre` | event | behaviour | behaviour | none | 24 | crop_grow_pre |
| `ExtractBlockOutlineRenderStateEvent` | event | behaviour | dispatch | behaviour | 25 | block_highlight |
| `IBaseRailBlockExtension.canMakeSlopes(state, level, pos)` | extension | behaviour | behaviour | none | 1 | rail_can_make_slopes |
| `IBaseRailBlockExtension.getRailDirection(state, level, pos, cart)` | extension | behaviour | behaviour | none | 1 | rail_direction |
| `IBaseRailBlockExtension.isFlexibleRail(state, level, pos)` | extension | behaviour | behaviour | none | 1 | rail_flexible |
| `IBaseRailBlockExtension.isValidRailShape(shape)` | extension | behaviour | behaviour | none | 1 | rail_valid_shape |
| `IBlockExtension.addLandingEffects(state, level, pos, stateBelow, entity, count)` | extension | behaviour | behaviour | none | 1 | add_landing_effects |
| `IBlockExtension.addRunningEffects(state, level, pos, entity)` | extension | behaviour | behaviour | none | 1 | add_running_effects |
| `IBlockExtension.canBeConnectedTo(state, direction, neighborBlock)` | extension | behaviour | behaviour | none | 1 | can_be_connected_to |
| `IBlockExtension.canBeHydrated(state, level, pos, fluid)` | extension | behaviour | behaviour | none | 1 | can_be_hydrated |
| `IBlockExtension.canDropFromExplosion(state, level, pos, explosion)` | extension | behaviour | none | behaviour | 2 | can_drop_from_explosion |
| `IBlockExtension.canEntityDestroy(state, level, pos, entity)` | extension | behaviour | behaviour | none | 7 | can_entity_destroy |
| `IBlockExtension.canHarvestBlock(state, level, pos, player)` | extension | behaviour | behaviour | behaviour | 7 | can_harvest_block |
| `IBlockExtension.canStickTo(state, otherState)` | extension | behaviour | none | behaviour | 1 | can_stick_to |
| `IBlockExtension.canSustainPlant(state, level, pos, direction, plantState)` | extension | behaviour | behaviour | behaviour | 14 | can_sustain_plant |
| `IBlockExtension.collisionExtendsVertically(state, level, pos, entity)` | extension | behaviour | behaviour | none | 2 | collision_extends_vertically |
| `IBlockExtension.getAdjacentBlockPathType(state, level, pos, mob, pathType)` | extension | behaviour | behaviour | none | 3 | adjacent_block_path_type |
| `IBlockExtension.getAppearance(state, level, pos, direction, neighborState, neighborPos)` | extension | behaviour | behaviour | none | 2 | block_appearance,level_block_appearance |
| `IBlockExtension.getBeaconColorMultiplier(state, level, pos, beaconPos)` | extension | behaviour | behaviour | none | 1 | beacon_color_multiplier |
| `IBlockExtension.getBlockPathType(state, level, pos, mob)` | extension | behaviour | behaviour | none | 4 | block_path_type |
| `IBlockExtension.getBounceRestitution(level, pos, state, entity)` | extension | behaviour | behaviour | behaviour | 848 | bounce_restitution |
| `IBlockExtension.getBubbleColumnDirection(state)` | extension | behaviour | behaviour | none | 38 | bubble_column_direction |
| `IBlockExtension.getCloneItemStack(level, pos, state, includeData, player)` | extension | behaviour | none | behaviour | 2 | clone_item_stack |
| `IBlockExtension.getEnchantPowerBonus(state, level, pos)` | extension | behaviour | behaviour | none | 5 | enchant_power_bonus |
| `IBlockExtension.getExpDrop(state, level, pos, blockEntity, breaker, tool)` | extension | behaviour | none | behaviour | 1 | exp_drop |
| `IBlockExtension.getExplosionResistance(state, level, pos, explosion)` | extension | behaviour | behaviour | behaviour | 104 | explosion_resistance,explosion_resistance |
| `IBlockExtension.getFireSpreadSpeed(state, level, pos, direction)` | extension | behaviour | behaviour | behaviour | 65 | fire_odds |
| `IBlockExtension.getFlammability(state, level, pos, direction)` | extension | behaviour | behaviour | behaviour | 65 | fire_odds |
| `IBlockExtension.getFriction(state, level, pos, entity)` | extension | behaviour | behaviour | dispatch | 7 | friction |
| `IBlockExtension.getLightEmission(state, level, pos)` | extension | behaviour | behaviour | dispatch | 45 | light_emission |
| `IBlockExtension.getMapColor(state, level, pos, defaultColor)` | extension | behaviour | behaviour | none | 27 | map_color,map_color_at |
| `IBlockExtension.getModelData(state, level, pos)` | extension | behaviour | behaviour | none | 4 | block_state_model_data,block_model_data |
| `IBlockExtension.getPistonPushReaction(state)` | extension | behaviour | behaviour | dispatch | 48 | push_reaction,piston_push_reaction |
| `IBlockExtension.getRelocability(level, pos, state)` | extension | behaviour | behaviour | none | 2 | block_relocatable_in_level,block_relocatable |
| `IBlockExtension.getRespawnPosition(state, entityType, level, pos, angle)` | extension | behaviour | behaviour | none | 1 | respawn_position |
| `IBlockExtension.getSoundType(state, level, pos, entity)` | extension | behaviour | behaviour | dispatch | 4 | sound_type |
| `IBlockExtension.getStateAtViewpoint(state, level, pos, viewpoint)` | extension | behaviour | behaviour | none | 1 | state_at_viewpoint |
| `IBlockExtension.getToolModifiedState(state, context, ability, simulate)` | extension | behaviour | behaviour | none | 2 | tool_modified_state |
| `IBlockExtension.getWeakChanges(state, level, pos)` | extension | behaviour | behaviour | none | 2 | weak_changes |
| `IBlockExtension.hasDynamicLightEmission(state)` | extension | behaviour | behaviour | behaviour | 97 | dynamic_light |
| `IBlockExtension.ignitedByLava(state, level, pos, direction)` | extension | behaviour | behaviour | none | 1 | ignited_by_lava |
| `IBlockExtension.isBurning(state, level, pos)` | extension | behaviour | behaviour | dispatch | 27 | is_burning |
| `IBlockExtension.isFertile(state, level, pos)` | extension | behaviour | behaviour | none | 1 | is_fertile |
| `IBlockExtension.isFireSource(state, level, pos, direction)` | extension | behaviour | behaviour | none | 1 | is_fire_source |
| `IBlockExtension.isFlammable(state, level, pos, direction)` | extension | behaviour | behaviour | behaviour | 65 | fire_odds |
| `IBlockExtension.isLadder(state, level, pos, entity)` | extension | behaviour | behaviour | dispatch | 12 | is_ladder |
| `IBlockExtension.isScaffolding(state, level, pos, entity)` | extension | behaviour | behaviour | none | 1 | is_scaffolding |
| `IBlockExtension.isSlimeBlock(state)` | extension | behaviour | none | behaviour | 1 | is_slime_block |
| `IBlockExtension.isStickyBlock(state)` | extension | behaviour | none | behaviour | 1 | is_sticky_block |
| `IBlockExtension.makesOpenTrapdoorAboveClimbable(state, level, pos, stateAbove)` | extension | behaviour | behaviour | dispatch | 9 | makes_open_trapdoor_above_climbable |
| `IBlockExtension.onBlockExploded(state, level, pos, explosion)` | extension | behaviour | none | behaviour | 15 | on_block_exploded |
| `IBlockExtension.onBlockStateChange(level, pos, oldState, newState)` | extension | behaviour | none | behaviour | 14 | on_block_state_change |
| `IBlockExtension.onCaughtFire(state, level, pos, direction, igniter, stack)` | extension | behaviour | behaviour | behaviour | 60 | on_caught_fire |
| `IBlockExtension.onDestroyedByPlayer(state, level, pos, player, stack, willHarvest, fluid)` | extension | behaviour | behaviour | none | 7 | on_destroyed_by_player |
| `IBlockExtension.onDestroyedByPushReaction(state, level, pos, direction, fluid)` | extension | behaviour | behaviour | none | 1 | on_destroyed_by_push_reaction |
| `IBlockExtension.onNeighborChange(state, level, pos, fromPos)` | extension | behaviour | behaviour | behaviour | 3 | on_neighbor_change |
| `IBlockExtension.onTreeGrow(state, level, posConsumer, random, pos, feature)` | extension | behaviour | behaviour | dispatch | 26 | on_tree_grow |
| `IBlockExtension.playFallSound(state, level, pos, entity)` | extension | behaviour | behaviour | dispatch | 4 | sound_type |
| `IBlockExtension.playStepSound(state, level, pos, entity, volume, pitch)` | extension | behaviour | behaviour | dispatch | 4 | sound_type |
| `IBlockExtension.rotate(state, level, pos, rotation)` | extension | behaviour | behaviour | dispatch | 23 | rotate |
| `IBlockExtension.shouldCheckWeakPower(state, level, pos, direction)` | extension | behaviour | none | behaviour | 2 | should_check_weak_power |
| `IBlockExtension.shouldDisplayFluidOverlay(state, level, pos, fluid)` | extension | behaviour | behaviour | dispatch | 5 | should_display_fluid_overlay_at,should_display_fluid_overlay |
| `IBlockExtension.shouldHideAdjacentFluidFace(state, direction, fluid)` | extension | behaviour | behaviour | dispatch | 5 | should_hide_adjacent_fluid_face_at,should_hide_adjacent_fluid_face |
| `IBlockExtension.supportsExternalFaceHiding(state)` | extension | behaviour | behaviour | behaviour | 52 | supports_external_face_hiding,accepts_external,supports_external_face_ |
| `IBlockGetterExtension.getAuxLightManager(BlockPos)` | extension | behaviour | behaviour | none | 1 | block_aux_light |
| `IBlockGetterExtension.getAuxLightManager(ChunkPos)` | extension | behaviour | behaviour | none | 1 | block_aux_light |
| `IBlockGetterExtension.getModelData(BlockPos)` | extension | behaviour | behaviour | behaviour | 3171 | model_data,model_data,block,block_tint |
| `IBlockStateExtension.addLandingEffects(state, level, pos, stateBelow, entity, count)` | extension | behaviour | behaviour | none | 1 | add_landing_effects |
| `IBlockStateExtension.addRunningEffects(state, level, pos, entity)` | extension | behaviour | behaviour | none | 1 | add_running_effects |
| `IBlockStateExtension.canBeConnectedTo(state, direction, neighborBlock)` | extension | behaviour | behaviour | none | 1 | can_be_connected_to |
| `IBlockStateExtension.canBeHydrated(state, level, pos, fluid)` | extension | behaviour | behaviour | none | 1 | can_be_hydrated |
| `IBlockStateExtension.canDropFromExplosion(state, level, pos, explosion)` | extension | behaviour | none | behaviour | 2 | can_drop_from_explosion |
| `IBlockStateExtension.canEntityDestroy(state, level, pos, entity)` | extension | behaviour | behaviour | none | 7 | can_entity_destroy |
| `IBlockStateExtension.canHarvestBlock(state, level, pos, player)` | extension | behaviour | behaviour | behaviour | 7 | can_harvest_block |
| `IBlockStateExtension.canStickTo(state, otherState)` | extension | behaviour | none | behaviour | 1 | can_stick_to |
| `IBlockStateExtension.canSustainPlant(state, level, pos, direction, plantState)` | extension | behaviour | behaviour | behaviour | 14 | can_sustain_plant |
| `IBlockStateExtension.collisionExtendsVertically(state, level, pos, entity)` | extension | behaviour | behaviour | none | 2 | collision_extends_vertically |
| `IBlockStateExtension.getAdjacentBlockPathType(state, level, pos, mob, pathType)` | extension | behaviour | behaviour | none | 3 | adjacent_block_path_type |
| `IBlockStateExtension.getAppearance(state, level, pos, direction, neighborState, neighborPos)` | extension | behaviour | behaviour | none | 2 | block_appearance,level_block_appearance |
| `IBlockStateExtension.getBeaconColorMultiplier(state, level, pos, beaconPos)` | extension | behaviour | behaviour | none | 1 | beacon_color_multiplier |
| `IBlockStateExtension.getBlockPathType(state, level, pos, mob)` | extension | behaviour | behaviour | none | 4 | block_path_type |
| `IBlockStateExtension.getBounceRestitution(level, pos, state, entity)` | extension | behaviour | behaviour | behaviour | 848 | bounce_restitution |
| `IBlockStateExtension.getBubbleColumnDirection(state)` | extension | behaviour | behaviour | none | 38 | bubble_column_direction |
| `IBlockStateExtension.getCloneItemStack(level, pos, state, includeData, player)` | extension | behaviour | none | behaviour | 2 | clone_item_stack |
| `IBlockStateExtension.getEnchantPowerBonus(state, level, pos)` | extension | behaviour | behaviour | none | 5 | enchant_power_bonus |
| `IBlockStateExtension.getExpDrop(state, level, pos, blockEntity, breaker, tool)` | extension | behaviour | none | behaviour | 1 | exp_drop |
| `IBlockStateExtension.getExplosionResistance(state, level, pos, explosion)` | extension | behaviour | behaviour | behaviour | 104 | explosion_resistance,explosion_resistance |
| `IBlockStateExtension.getFireSpreadSpeed(state, level, pos, direction)` | extension | behaviour | behaviour | behaviour | 65 | fire_odds |
| `IBlockStateExtension.getFlammability(state, level, pos, direction)` | extension | behaviour | behaviour | behaviour | 65 | fire_odds |
| `IBlockStateExtension.getFriction(state, level, pos, entity)` | extension | behaviour | behaviour | dispatch | 7 | friction |
| `IBlockStateExtension.getLightEmission(state, level, pos)` | extension | behaviour | behaviour | dispatch | 45 | light_emission |
| `IBlockStateExtension.getModelData(state, level, pos)` | extension | behaviour | behaviour | none | 4 | block_state_model_data,block_model_data |
| `IBlockStateExtension.getRelocability(level, pos, state)` | extension | behaviour | behaviour | none | 2 | block_relocatable_in_level,block_relocatable |
| `IBlockStateExtension.getRespawnPosition(state, entityType, level, pos, angle)` | extension | behaviour | behaviour | none | 1 | respawn_position |
| `IBlockStateExtension.getSoundType(state, level, pos, entity)` | extension | behaviour | behaviour | dispatch | 4 | sound_type |
| `IBlockStateExtension.getStateAtViewpoint(state, level, pos, viewpoint)` | extension | behaviour | behaviour | none | 1 | state_at_viewpoint |
| `IBlockStateExtension.getToolModifiedState(state, context, ability, simulate)` | extension | behaviour | behaviour | none | 2 | tool_modified_state |
| `IBlockStateExtension.getWeakChanges(state, level, pos)` | extension | behaviour | behaviour | none | 2 | weak_changes |
| `IBlockStateExtension.hasDynamicLightEmission(state)` | extension | behaviour | behaviour | behaviour | 97 | dynamic_light |
| `IBlockStateExtension.ignitedByLava(state, level, pos, direction)` | extension | behaviour | behaviour | none | 1 | ignited_by_lava |
| `IBlockStateExtension.isBurning(state, level, pos)` | extension | behaviour | behaviour | dispatch | 27 | is_burning |
| `IBlockStateExtension.isFertile(state, level, pos)` | extension | behaviour | behaviour | none | 1 | is_fertile |
| `IBlockStateExtension.isFireSource(state, level, pos, direction)` | extension | behaviour | behaviour | none | 1 | is_fire_source |
| `IBlockStateExtension.isFlammable(state, level, pos, direction)` | extension | behaviour | behaviour | behaviour | 65 | fire_odds |
| `IBlockStateExtension.isLadder(state, level, pos, entity)` | extension | behaviour | behaviour | dispatch | 12 | is_ladder |
| `IBlockStateExtension.isScaffolding(state, level, pos, entity)` | extension | behaviour | behaviour | none | 1 | is_scaffolding |
| `IBlockStateExtension.isSlimeBlock(state)` | extension | behaviour | none | behaviour | 1 | is_slime_block |
| `IBlockStateExtension.isStickyBlock(state)` | extension | behaviour | none | behaviour | 1 | is_sticky_block |
| `IBlockStateExtension.onBlockExploded(state, level, pos, explosion)` | extension | behaviour | none | behaviour | 15 | on_block_exploded |
| `IBlockStateExtension.onBlockStateChange(level, pos, oldState, newState)` | extension | behaviour | none | behaviour | 14 | on_block_state_change |
| `IBlockStateExtension.onCaughtFire(state, level, pos, direction, igniter, stack)` | extension | behaviour | behaviour | behaviour | 60 | on_caught_fire |
| `IBlockStateExtension.onDestroyedByPlayer(state, level, pos, player, stack, willHarvest, fluid)` | extension | behaviour | behaviour | none | 7 | on_destroyed_by_player |
| `IBlockStateExtension.onDestroyedByPushReaction(state, level, pos, direction, fluid)` | extension | behaviour | behaviour | none | 1 | on_destroyed_by_push_reaction |
| `IBlockStateExtension.onNeighborChange(state, level, pos, fromPos)` | extension | behaviour | behaviour | behaviour | 3 | on_neighbor_change |
| `IBlockStateExtension.onTreeGrow(state, level, posConsumer, random, pos, feature)` | extension | behaviour | behaviour | dispatch | 26 | on_tree_grow |
| `IBlockStateExtension.playFallSound(state, level, pos, entity)` | extension | behaviour | behaviour | dispatch | 4 | sound_type |
| `IBlockStateExtension.playStepSound(state, level, pos, entity, volume, pitch)` | extension | behaviour | behaviour | dispatch | 4 | sound_type |
| `IBlockStateExtension.rotate(state, level, pos, rotation)` | extension | behaviour | behaviour | dispatch | 23 | rotate |
| `IBlockStateExtension.shouldCheckWeakPower(state, level, pos, direction)` | extension | behaviour | none | behaviour | 2 | should_check_weak_power |
| `IBlockStateExtension.shouldDisplayFluidOverlay(state, level, pos, fluid)` | extension | behaviour | behaviour | dispatch | 5 | should_display_fluid_overlay_at,should_display_fluid_overlay |
| `IBlockStateExtension.shouldHideAdjacentFluidFace(state, direction, fluid)` | extension | behaviour | behaviour | dispatch | 5 | should_hide_adjacent_fluid_face_at,should_hide_adjacent_fluid_face |
| `IBlockStateExtension.supportsExternalFaceHiding(state)` | extension | behaviour | behaviour | behaviour | 52 | supports_external_face_hiding,accepts_external,supports_external_face_ |
| `IFallableExtension.IFallableExtension.fallingTick(level, currentPosition, entity)` | extension | behaviour | behaviour | none | 4 | falling_tick,client_falling_tick |
| `NoteBlockEvent.Change` | event | behaviour | behaviour | behaviour | 21 | note_block_change |
| `NoteBlockEvent.Play` | event | behaviour | behaviour | none | 36 | note_block_play |
| `PistonEvent.Post` | event | behaviour | behaviour | behaviour | 21 | piston_post |
| `PistonEvent.Pre` | event | behaviour | behaviour | none | 1 | piston_pre |
| `PlayerInteractEvent.LeftClickBlock` | event | behaviour | behaviour | behaviour | 21 | left_click_block |
| `PlayerInteractEvent.RightClickBlock` | event | behaviour | behaviour | behaviour | 45 | right_click_block |

### data

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `Recipe book categories` | system | dispatch | dispatch | none | 1 | recipe_book_categor |
| `RecipesReceivedEvent` | event | dispatch | none | dispatch | 7 | recipes_received |
| `Biome modifiers` | system | behaviour | behaviour | none | 34 | biome_modifier |
| `BlockDropsEvent` | event | behaviour | behaviour | behaviour | 72 | loot_drops,block_drops |
| `Chunk data load/save (`ChunkDataEvent`)` | system | behaviour | behaviour | behaviour | 3 | chunk_data |
| `ChunkDataEvent.Load` | event | behaviour | behaviour | behaviour | 12 | chunk_data_load |
| `ChunkDataEvent.Save` | event | behaviour | behaviour | none | 1 | chunk_data_save |
| `Data attachments` | system | behaviour | behaviour | behaviour | 164 | attachment |
| `Data maps` | system | behaviour | behaviour | dispatch | 30 | data_map |
| `DataMapsUpdatedEvent` | event | behaviour | behaviour | none | 2 | data_maps_updated |
| `DefaultDataComponentsBoundEvent` | event | behaviour | behaviour | none | 3 | default_components_bound |
| `Global loot modifiers` | system | behaviour | behaviour | dispatch | 4 | loot_modifier |
| `IDataComponentHolderExtension.addToTooltip(DataComponentType<T>, Item.TooltipContext, TooltipDisplay, Consumer<Component>, TooltipFlag)` | extension | behaviour | behaviour | none | 1 | component_tooltip,component_tooltip,item_resource_component_tooltip |
| `IDataComponentHolderExtension.addToTooltip(Supplier<? extends DataComponentType<T>>, Item.TooltipContext, TooltipDisplay, Consumer<Component>, TooltipFlag)` | extension | behaviour | behaviour | none | 1 | component_tooltip,component_tooltip,item_resource_component_tooltip |
| `Key mappings` | system | behaviour | behaviour | none | 6 | key_mapping |
| `LivingDropsEvent` | event | behaviour | behaviour | behaviour | 80 | loot_drops,living_drops |
| `Load conditions (`ICondition`)` | system | behaviour | behaviour | behaviour | 83 | load_condition|conditions?_ |
| `LootTableLoadEvent` | event | behaviour | behaviour | behaviour | 848 | loot_table_load |
| `ModifyDefaultComponentsEvent` | event | behaviour | behaviour | behaviour | 843 | modify_default_components |
| `Moving structures (contraptions)` | system | behaviour | behaviour | behaviour | 2 | moving_structure|structure_assembl|contraption|disassemble |
| `RegisterDataMapTypesEvent` | event | behaviour | behaviour | none | 9 | data_map_types |
| `RegisterEvent` | event | behaviour | behaviour | behaviour | 3217 | component_types,enchant_effect,loot_function,loot_condition,blocks,ite |
| `RegisterRecipePropertiesEvent` | event | behaviour | behaviour | behaviour | 98 | recipe_property_sets |
| `Structure modifiers` | system | behaviour | behaviour | behaviour | 219 | structure_modifier|structure |
| `Tags` | system | behaviour | behaviour | behaviour | 255 | /tags?[/_]|_tags?_|tag_ |
| `Worldgen (dimensions, chunk generators, biome sources, density functions, structure types)` | system | behaviour | behaviour | behaviour | 205 | chunk_generator|biome_source|density_function|structure_type|dimension |

### world

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ChunkEvent.Load` | event | behaviour | behaviour | dispatch | 16 | chunk_load,client_chunk_load |
| `ChunkEvent.Unload` | event | behaviour | behaviour | none | 5 | chunk_unload,client_chunk_unload |
| `ChunkTicketLevelUpdatedEvent` | event | behaviour | none | behaviour | 133 | chunk_ticket_level_updated |
| `ChunkWatchEvent.Sent` | event | behaviour | behaviour | behaviour | 114 | chunk_sent |
| `ChunkWatchEvent.UnWatch` | event | behaviour | none | behaviour | 110 | chunk_unwatch |
| `ChunkWatchEvent.Watch` | event | behaviour | behaviour | behaviour | 112 | chunk_watch |
| `Forced chunks (ticket controllers)` | system | behaviour | behaviour | behaviour | 11 | ticket_controller|forced_chunk |
| `ILevelExtension.getCapability(BlockCapability<T, C>, BlockPos, BlockState, BlockEntity, C)` | extension | behaviour | behaviour | behaviour | 144 | capability |
| `ILevelExtension.getCapability(BlockCapability<T, C>, BlockPos, C)` | extension | behaviour | behaviour | behaviour | 144 | capability |
| `ILevelExtension.getCapability(BlockCapability<T, Void>, BlockPos)` | extension | behaviour | behaviour | behaviour | 144 | capability |
| `ILevelExtension.getCapability(BlockCapability<T, Void>, BlockPos, BlockState, BlockEntity)` | extension | behaviour | behaviour | behaviour | 144 | capability |
| `ILevelExtension.getDescription()` | extension | behaviour | behaviour | behaviour | 322 | description |
| `ILevelExtension.getDescriptionKey()` | extension | behaviour | behaviour | none | 5 | description_key |
| `ILevelExtension.getModelDataManager()` | extension | behaviour | behaviour | behaviour | 61 | level_model_data,request_model_data_update |
| `ILevelExtension.getSessionData()` | extension | behaviour | behaviour | behaviour | 21 | Level |
| `ILevelExtension.invalidateCapabilities(BlockPos)` | extension | behaviour | behaviour | none | 2 | invalidate_capabilities |
| `ILevelExtension.invalidateCapabilities(ChunkPos)` | extension | behaviour | behaviour | none | 1 | invalidate_chunk_capabilities |
| `ILevelReaderExtension.holder(ResourceKey<T>)` | extension | behaviour | behaviour | behaviour | 10 | registry_entry |
| `ILevelReaderExtension.holderOrThrow(ResourceKey<T>)` | extension | behaviour | behaviour | behaviour | 10 | registry_entry |
| `ILevelReaderExtension.isAreaLoaded(BlockPos, int)` | extension | behaviour | behaviour | none | 2 | is_area_loaded,is_area_loaded |
| `LevelTickEvent.Post` | event | behaviour | behaviour | behaviour | 37 | level_tick_post |
| `LevelTickEvent.Pre` | event | behaviour | behaviour | behaviour | 845 | level_tick_pre |
| `PlayLevelSoundEvent.AtPosition` | event | behaviour | behaviour | behaviour | 5 | play_level_sound_at_position |
| `ServerStartedEvent` | event | behaviour | behaviour | behaviour | 15 | world_lifecycle,server_started |
| `ServerStartingEvent` | event | behaviour | behaviour | behaviour | 10 | world_lifecycle,server_starting |
| `ServerStoppedEvent` | event | behaviour | behaviour | behaviour | 9 | world_lifecycle,server_stopped |
| `ServerStoppingEvent` | event | behaviour | behaviour | behaviour | 3 | world_lifecycle,server_stopping |

### other

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `AddSectionGeometryEvent` | event | none | none | none | 0 | add_section_geometry |
| `ComputeFovModifierEvent` | event | none | none | none | 0 | compute_fov_modifier |
| `DifficultyChangeEvent` | event | none | none | none | 0 | difficulty_changed |
| `PlayerInteractEvent.LeftClickEmpty` | event | none | none | none | 0 | left_click_empty |
| `PlayerInteractEvent.RightClickEmpty` | event | none | none | none | 0 | right_click_empty |
| `ViewportEvent.ComputeFov` | event | none | none | none | 0 | compute_fov |
| `CustomClickActionEvent` | event | dispatch | dispatch | dispatch | 14 | custom_click_action |
| `VillageSiegeEvent` | event | dispatch | none | dispatch | 1 | village_siege |
| `AlterGroundEvent` | event | behaviour | behaviour | dispatch | 37 | alter_ground |
| `CriticalHitEvent` | event | behaviour | none | behaviour | 48 | critical_hit |
| `CustomizeGuiOverlayEvent.BossEventProgress` | event | behaviour | behaviour | behaviour | 2 | customize_boss_event_progress |
| `EndermanAngerEvent` | event | behaviour | dispatch | behaviour | 2 | enderman_anger |
| `ExtendPoiTypesEvent` | event | behaviour | behaviour | dispatch | 3 | extend_poi_types |
| `FlipFrameEvent` | event | behaviour | behaviour | behaviour | 25 | flip_frame |
| `Game tests` | system | behaviour | behaviour | behaviour | 24 | game_test|register_game_tests |
| `GameRuleChangedEvent` | event | behaviour | behaviour | behaviour | 32 | game_rule_changed |
| `GameShuttingDownEvent` | event | behaviour | behaviour | none | 1 | game_shutting_down |
| `InputEvent.Key` | event | behaviour | behaviour | none | 21 | input_key,key_mapping_pre |
| `Mod loading (FML, `neoforge.mods.toml`, dependencies)` | system | behaviour | behaviour | behaviour | 113 | mod_manifest|manifest|dependency_order|mod_deps|load_order|mod_package |
| `ModelEvent.ModifyBakingResult` | event | behaviour | behaviour | none | 1 | modify_baking_result |
| `MovementInputUpdateEvent` | event | behaviour | behaviour | behaviour | 6 | movement_input |
| `NewRegistryEvent` | event | behaviour | behaviour | behaviour | 30 | declare |
| `PlaySoundEvent` | event | behaviour | behaviour | dispatch | 38 | play_sound |
| `PlaySoundSourceEvent` | event | behaviour | behaviour | none | 3 | play_sound_source |
| `PlayStreamingSourceEvent` | event | behaviour | behaviour | none | 3 | play_streaming_source |
| `RegisterCauldronInteractionEvent.Dispatcher` | event | behaviour | behaviour | behaviour | 1414 | register,register_cauldron_interaction |
| `RegisterDebugEntriesEvent` | event | behaviour | behaviour | dispatch | 24 | debug_entry_lines,register_debug_entries |
| `RegisterGameRuleCategoryEvent` | event | behaviour | behaviour | dispatch | 5 | game_rule_category |
| `SelectMusicEvent` | event | behaviour | behaviour | none | 92 | music |
| `ServerAboutToStartEvent` | event | behaviour | behaviour | dispatch | 10 | server_about_to_start |
| `ServerChatEvent` | event | behaviour | none | behaviour | 30 | server_chat |
| `SoundEngineLoadEvent` | event | behaviour | behaviour | none | 3 | sound_engine_load |
| `SubmitCustomGeometryEvent` | event | behaviour | behaviour | none | 12 | submit_custom_geometry |
| `SweepAttackEvent` | event | behaviour | dispatch | behaviour | 76 | sweep_attack |
| `ToastAddEvent` | event | behaviour | behaviour | dispatch | 13 | toast_add |
| `VanillaGameEvent` | event | behaviour | behaviour | behaviour | 23 | vanilla_game_event |
| `WindowResizeEvent` | event | behaviour | behaviour | none | 4 | window_resize |

### systems (parity)

| System | Parity | Now | Tests matched by name |
| --- | ---: | ---: | ---: |
| Mod loading (FML, `neoforge.mods.toml`, dependencies) | ✅ | behaviour | 113 |
| Load phases (construct, common setup, load complete, IMC) | ✅ | behaviour | 4 |
| Event bus: all 389 NeoForge events | 🟡 388 answered, 1 partial, 0 missing | none | 0 |
| Built-in registries (`DeferredRegister`: blocks, items, entities, BEs, menus, so | ✅ | dispatch | 7 |
| Custom registries (`NewRegistryEvent`) | ✅ native and wasm | behaviour | 19 |
| Datapack registries | ✅ | behaviour | 33 |
| Config (`ModConfigSpec`, sync to client) | ✅ | none | 0 |
| Load conditions (`ICondition`) | ✅ | behaviour | 83 |
| Networking (`RegisterPayloadHandlersEvent`) | ✅ | behaviour | 199 |
| Configuration tasks | ✅ native and wasm | behaviour | 3 |
| Permissions (`PermissionAPI`) | ✅ native and wasm | behaviour | 32 |
| Commands (`RegisterCommandsEvent`, client commands, argument types) | ✅ | behaviour | 4 |
| Game tests | ✅ | behaviour | 24 |
| Fake players | ✅ | behaviour | 18 |
| Capabilities (item / fluid / energy on blocks, entities, items) | ✅ | behaviour | 67 |
| Data attachments | ✅ | behaviour | 164 |
| Data maps | ✅ | behaviour | 30 |
| Tags | ✅ | behaviour | 255 |
| Recipes (custom types, serializers, ingredients) | ✅ | behaviour | 194 |
| Recipe book categories | ✅ | dispatch | 1 |
| Global loot modifiers | 🟡 data route runs at the `loot_drops` step (block, mob and use drops) and on container first rolls, fishing, brushing and `/loot`; conditions see the table, block, tool, explosion, `this` entity, origin place and `killed_by_player`; vault, trial spawner, armor stand and gift rolls, and `attacker` predicates are not covered | behaviour | 4 |
| Biome modifiers | ✅ | behaviour | 34 |
| Structure modifiers | 🟡 | behaviour | 219 |
| Worldgen (dimensions, chunk generators, biome sources, density functions, struct | ✅ | behaviour | 205 |
| Entity attributes and spawn placements | ✅ | behaviour | 1 |
| Forced chunks (ticket controllers) | ✅ | behaviour | 11 |
| Item abilities | ✅ | behaviour | 4 |
| Villager trades, brewing, fuel | ✅ | behaviour | 80 |
| Custom stats, game rules, creative tabs, sound events | ✅ | behaviour | 48 |
| Fluid types (`FluidType`) | ✅ | behaviour | 212 |
| Chunk data load/save (`ChunkDataEvent`) | ✅ | behaviour | 3 |
| GUI layers | ✅ | behaviour | 4 |
| Key mappings | ✅ | behaviour | 6 |
| Entity renderers and layers | ✅ | behaviour | 52 |
| Block entity renderers | ✅ | behaviour | 71 |
| Models (loaders, standalone, baking result) | 🟡 | behaviour | 18 |
| `ModelData` (dynamic block models) | ❌ blocked on design (needs public 26.3 docs) | behaviour | 19 |
| Render pipelines and shaders | ✅ | behaviour | 4 |
| Particles (providers, groups) | ✅ | behaviour | 2 |
| Item decorations and tooltips | ✅ | behaviour | 116 |
| Client extensions: effects (visibility, HUD and inventory icons) | ✅ | behaviour | 5 |
| Client extensions: blocks (hit and break particles, sounds) | ✅ except dynamic tints | behaviour | 10 |
| Client extensions: items (arm pose, bob, spread, scope, first-person overlay, ha | ✅ / 🟡 | behaviour | 44 |
| Client extensions: armour (layer tint, texture, dye) | ✅ custom 3D model ❌ | behaviour | 5 |
| Client extensions: fluids (textures, tint, fog) | ✅ | behaviour | 19 |
| Map decoration renderers | ✅ | behaviour | 8 |
| Hidden neighbour faces (`hidesNeighborFace`) | ❌ the mesher's tables can't hold these answers | none | 0 |
| Moving structures (contraptions) | ✅ core done, explosions break carried blocks, carried block entities drawn and synced | behaviour | 2 |

Systems marked `none` with 0 tests and "see events / extension units" are aggregates of the event and extension rows (not counted in the totals).

## Ranked: untested or dispatch-only hooks

157 of 924 hooks have no behaviour evidence (78 none, 79 dispatch-only). Ranked by strength, then by the number of NeoForge events/rows that name the hook. Top 150 here; every hook is in the TSV (`kind=hook`).

| # | Hook | Now | Area | NeoForge rows naming it | Side |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | `menu_extra_data` | none | menus | 2 | server |
| 2 | `register_face_hiders` | none | registries | 2 | client |
| 3 | `register_face_hiding` | none | registries | 2 | client |
| 4 | `render_name_tag` | none | client rendering | 2 | client |
| 5 | `add_section_geometry` | none | other | 1 | client |
| 6 | `client_chat` | none | client rendering | 1 | client |
| 7 | `client_disconnecting` | none | client rendering | 1 | client |
| 8 | `client_player_change_game_type` | none | client rendering | 1 | client |
| 9 | `client_player_clone` | none | client rendering | 1 | client |
| 10 | `client_player_logging_in` | none | client rendering | 1 | client |
| 11 | `client_player_logging_out` | none | client rendering | 1 | client |
| 12 | `compute_fov` | none | other | 1 | client |
| 13 | `compute_fov_modifier` | none | other | 1 | client |
| 14 | `configure_main_render_target` | none | client rendering | 1 | client |
| 15 | `debug_entry_lines` | none | other | 1 | client |
| 16 | `difficulty_changed` | none | other | 1 | server |
| 17 | `enchant_effect` | none | living | 1 | server |
| 18 | `enchantment_level_set` | none | items | 1 | server |
| 19 | `left_click_empty` | none | other | 1 | client |
| 20 | `mouse_button_post` | none | items | 1 | client |
| 21 | `permissions_changed` | none | commands | 1 | server |
| 22 | `player_enchant_item` | none | players | 1 | server |
| 23 | `player_flyable_fall` | none | players | 1 | server |
| 24 | `player_item_smithed` | none | players | 1 | server |
| 25 | `register_color_resolvers` | none | registries | 1 | client |
| 26 | `register_particle_groups` | none | registries | 1 | client |
| 27 | `register_particle_providers` | none | registries | 1 | client |
| 28 | `render_arm` | none | client rendering | 1 | client |
| 29 | `render_gui_post` | none | client rendering | 1 | client |
| 30 | `render_item_in_frame` | none | client rendering | 1 | client |
| 31 | `right_click_empty` | none | other | 1 | client |
| 32 | `screen_preedit_post` | none | client rendering | 1 | client |
| 33 | `block_damage_abort` | none | living | 0 | server |
| 34 | `block_form` | none | blocks | 0 | server |
| 35 | `block_step_on` | none | blocks | 0 | server |
| 36 | `brewing_complete` | none | items | 0 | server |
| 37 | `brewing_start` | none | items | 0 | server |
| 38 | `celestial_sky` | none | other | 0 | client |
| 39 | `compost_item` | none | items | 0 | server |
| 40 | `crafter_craft` | none | items | 0 | server |
| 41 | `entity_toggle_glide` | none | entities | 0 | server |
| 42 | `furnace_burn` | none | other | 0 | server |
| 43 | `furnace_extract` | none | other | 0 | server |
| 44 | `furnace_start_smelt` | none | items | 0 | server |
| 45 | `hanging_place` | none | other | 0 | server |
| 46 | `has_analog_output` | none | other | 0 | server |
| 47 | `hopper_pickup_item` | none | items | 0 | server |
| 48 | `hurt_camera` | none | client rendering | 0 | client |
| 49 | `is_signal_source` | none | other | 0 | server |
| 50 | `leaves_decay` | none | other | 0 | server |
| 51 | `menu_slot_take` | none | menus | 0 | server |
| 52 | `moisture_change` | none | other | 0 | server |
| 53 | `panel_event` | none | other | 0 | client |
| 54 | `player_deep_sleep` | none | players | 0 | server |
| 55 | `player_jump` | none | players | 0 | server |
| 56 | `player_loom_pattern_select` | none | players | 0 | server |
| 57 | `player_open_sign` | none | players | 0 | server |
| 58 | `player_pickup_arrow` | none | players | 0 | server |
| 59 | `player_recipe_book_click` | none | menus | 0 | server |
| 60 | `player_recipe_book_settings_change` | none | menus | 0 | server |
| 61 | `player_riptide` | none | players | 0 | server |
| 62 | `player_shield_disable` | none | players | 0 | server |
| 63 | `player_stonecutter_recipe_select` | none | players | 0 | server |
| 64 | `player_teleport_end_gateway` | none | players | 0 | server |
| 65 | `player_totem` | none | players | 0 | server |
| 66 | `player_trade` | none | players | 0 | server |
| 67 | `player_unleash_entity` | none | players | 0 | server |
| 68 | `prepare_item_enchant` | none | items | 0 | server |
| 69 | `register_model_selectors` | none | registries | 0 | client |
| 70 | `scheduled_task` | none | other | 0 | server |
| 71 | `sculk_bloom` | none | other | 0 | server |
| 72 | `shader_params` | none | client rendering | 0 | client |
| 73 | `sign_changed` | none | other | 0 | server |
| 74 | `sponge_absorb` | none | other | 0 | server |
| 75 | `thunder_change` | none | other | 0 | server |
| 76 | `tnt_primed` | none | other | 0 | server |
| 77 | `vault_loot` | none | data | 0 | server |
| 78 | `vehicle_moved` | none | entities | 0 | server |
| 79 | `get_enchantment_level_for` | dispatch | items | 3 | both |
| 80 | `ender_entity_teleport` | dispatch | entities | 2 | server |
| 81 | `anvil_craft_post` | dispatch | items | 1 | server |
| 82 | `anvil_craft_pre` | dispatch | items | 1 | server |
| 83 | `calculate_player_turn` | dispatch | players | 1 | client |
| 84 | `camera_distance` | dispatch | client rendering | 1 | client |
| 85 | `camera_shake` | dispatch | client rendering | 1 | client |
| 86 | `can_player_sleep` | dispatch | players | 1 | server |
| 87 | `client_information_updated` | dispatch | client rendering | 1 | server |
| 88 | `client_pause_change_post` | dispatch | client rendering | 1 | client |
| 89 | `client_pause_change_pre` | dispatch | client rendering | 1 | client |
| 90 | `client_started` | dispatch | client rendering | 1 | client |
| 91 | `custom_click_action` | dispatch | other | 1 | server |
| 92 | `hand_drawn` | dispatch | client rendering | 1 | client |
| 93 | `item_crafted` | dispatch | items | 1 | server |
| 94 | `item_smelted` | dispatch | items | 1 | server |
| 95 | `map_decoration_types` | dispatch | data | 1 | both |
| 96 | `mob_effect_expired` | dispatch | players | 1 | server |
| 97 | `player_advancement_done` | dispatch | players | 1 | server |
| 98 | `player_break_speed` | dispatch | players | 1 | both |
| 99 | `player_destroy_item` | dispatch | players | 1 | server |
| 100 | `player_load_from_file` | dispatch | players | 1 | server |
| 101 | `player_login` | dispatch | networking | 1 | server |
| 102 | `player_spawn_phantoms` | dispatch | players | 1 | server |
| 103 | `player_start_tracking` | dispatch | players | 1 | server |
| 104 | `player_stop_tracking` | dispatch | players | 1 | server |
| 105 | `player_tab_list_name_format` | dispatch | players | 1 | server |
| 106 | `recipes_received` | dispatch | data | 1 | client |
| 107 | `register_block_tint_sources` | dispatch | registries | 1 | client |
| 108 | `register_client_commands` | dispatch | commands | 1 | client |
| 109 | `register_json_animation_types` | dispatch | registries | 1 | client |
| 110 | `register_render_pipelines` | dispatch | registries | 1 | client |
| 111 | `register_special_model_renderer` | dispatch | registries | 1 | client |
| 112 | `village_siege` | dispatch | other | 1 | server |
| 113 | `world_drawn` | dispatch | client rendering | 1 | client |
| 114 | `bounce_on` | dispatch | other | 0 | server |
| 115 | `brewing_fuel` | dispatch | items | 0 | server |
| 116 | `camera_submersion` | dispatch | client rendering | 0 | client |
| 117 | `can_survive` | dispatch | other | 0 | server |
| 118 | `chat_history_capacity` | dispatch | other | 0 | client |
| 119 | `container_mouse_input_pre` | dispatch | menus | 0 | client |
| 120 | `crafting_recipe_choice` | dispatch | items | 0 | both |
| 121 | `creeper_ignite` | dispatch | other | 0 | server |
| 122 | `creeper_power` | dispatch | other | 0 | server |
| 123 | `entities_load` | dispatch | entities | 0 | server |
| 124 | `entity_outline` | dispatch | entities | 0 | client |
| 125 | `entity_portal` | dispatch | entities | 0 | server |
| 126 | `exp_bottle` | dispatch | players | 0 | server |
| 127 | `export_ended` | dispatch | players | 0 | client |
| 128 | `firework_explode` | dispatch | players | 0 | server |
| 129 | `framerate_limit` | dispatch | other | 0 | client |
| 130 | `furnace_smelt` | dispatch | items | 0 | server |
| 131 | `heart_blink` | dispatch | other | 0 | client |
| 132 | `hopper_inventory_search` | dispatch | menus | 0 | server |
| 133 | `item_bar` | dispatch | items | 0 | client |
| 134 | `map_decorations` | dispatch | data | 0 | client |
| 135 | `may_place_on` | dispatch | other | 0 | server |
| 136 | `menu_background` | dispatch | menus | 0 | client |
| 137 | `mod_container_viewers` | dispatch | menus | 0 | server |
| 138 | `mod_slot_changed` | dispatch | menus | 0 | server |
| 139 | `mod_slot_will_change` | dispatch | menus | 0 | server |
| 140 | `music_layers` | dispatch | other | 0 | client |
| 141 | `player_bed_enter` | dispatch | players | 0 | server |
| 142 | `player_change_beacon_effect` | dispatch | players | 0 | server |
| 143 | `player_client_loaded_world` | dispatch | client rendering | 0 | server |
| 144 | `player_elytra_boost` | dispatch | players | 0 | server |
| 145 | `player_exp_cooldown_change` | dispatch | players | 0 | server |
| 146 | `player_handshake` | dispatch | networking | 0 | server |
| 147 | `player_item_cooldown` | dispatch | players | 0 | server |
| 148 | `player_stays_on_ground_surface` | dispatch | players | 0 | both |
| 149 | `player_velocity` | dispatch | players | 0 | server |
| 150 | `portal_create` | dispatch | living | 0 | server |

Weak hooks by area: commands 1 none + 1 dispatch, menus 4 none + 6 dispatch, networking 0 none + 2 dispatch, registries 6 none + 4 dispatch, client rendering 14 none + 12 dispatch, players 15 none + 21 dispatch, living 2 none + 2 dispatch, entities 2 none + 4 dispatch, items 9 none + 10 dispatch, blocks 2 none + 0 dispatch, data 1 none + 3 dispatch, world 0 none + 1 dispatch, other 22 none + 13 dispatch.

## Work packages

Split of the untested and weak routes (hooks, host and Registrar methods that NeoForge rows name, plus labelled hooks no row names) by area. Each lists its units with the NeoForge semantic and a test shape.

| Package | Test module to add | Weak units | Listed | Backlog |
| --- | ---: | ---: | ---: | ---: |
| [blocks](design/mod-api/test-packages/blocks.md) | `crates/horizon-client/src/game/blocks/neoforge_coverage_blocks_tests.rs` | 2 | 2 | 0 |
| [items](design/mod-api/test-packages/items.md) | `crates/horizon-client/src/game/items/neoforge_coverage_items_tests.rs` | 20 | 20 | 0 |
| [entities](design/mod-api/test-packages/entities.md) | `crates/horizon-client/src/game/entities/neoforge_coverage_entities_tests.rs` | 11 | 11 | 0 |
| [players-and-menus](design/mod-api/test-packages/players-and-menus.md) | `crates/horizon-client/src/game/interface/neoforge_coverage_players_tests.rs` | 48 | 48 | 0 |
| [world-and-fluids](design/mod-api/test-packages/world-and-fluids.md) | `crates/horizon-client/src/game/world/neoforge_coverage_world_tests.rs` | 2 | 2 | 0 |
| [client-rendering](design/mod-api/test-packages/client-rendering.md) | `crates/horizon-client/src/game/interface/neoforge_coverage_client_tests.rs` | 27 | 27 | 0 |
| [networking-and-registries](design/mod-api/test-packages/networking-and-registries.md) | `crates/horizon-client/src/game/network/neoforge_coverage_network_tests.rs` | 15 | 15 | 0 |
| [data-and-other](design/mod-api/test-packages/data-and-other.md) | `crates/horizon-client/src/game/modding/neoforge_coverage_data_tests.rs` | 53 | 53 | 0 |

## Other findings

### Tests ignored for reasons other than `daily` (192)

| File | Test | Reason |
| --- | ---: | ---: |
| `crates/cargo-horizon-mod/src/layouts.rs` | `field_changes_invalidate_the_cached_probe` | compiles the real layout probe (minutes cold) |
| `crates/cargo-horizon-mod/tests/internals.rs` | `write_launcher_actor` | fixture writer subprocess only |
| `crates/horizon-client-core/src/lang.rs` | `every_lang_file_of_a_pack_reads` | needs a downloaded pack in HORIZON_LANG_PACK_DIR |
| `crates/horizon-client-render/src/gfx/crumbling_tests.rs` | `crack_samples_stay_aligned_between_stages` | requires a Vulkan/Metal/DX12 adapter |
| `crates/horizon-client-render/src/gfx/entity_batch.rs` | `benchmark_entity_batch` | manual production-helper microbenchmark |
| `crates/horizon-client-render/src/gfx/hdr.rs` | `a_frame_without_room_keeps_no_targets_and_the_next_makes_them` | requires a Vulkan/Metal/DX12 adapter |
| `crates/horizon-client-render/src/gfx/occlusion/tests.rs` | `search_cost` | bare |
| `crates/horizon-client-render/src/gfx/pack_post/indirect_tests.rs` | `an_unsupported_indirect_device_keeps_the_direct_and_render_passes` | requires an explicit capability mask |
| `crates/horizon-client-render/src/gfx/pack_post/material_demand_tests.rs` | `material_demand_follows_usable_bindings_and_custom_overrides` | requires a Vulkan/Metal/DX12 adapter |
| `crates/horizon-client-render/src/gfx/pack_sky_visibility_tests.rs` | `pack_sky_property_gates_native_fallback_submissions` | requires a Vulkan/Metal/DX12 adapter |
| `crates/horizon-client-render/src/gfx/pack_sky_visibility_tests.rs` | `pack_sky_property_hides_disc_horizon_sunset_and_void_pixels` | requires a Vulkan/Metal/DX12 adapter |
| `crates/horizon-client-render/src/gfx/pack_sky_visibility_tests.rs` | `pack_sun_and_moon_properties_control_independent_pixels` | requires a Vulkan/Metal/DX12 adapter |
| `crates/horizon-client-render/src/gfx/pack_uniforms.rs` | `core_matrix_inputs_render_provider_values` | requires a host GPU; run with --ignored --nocapture |
| `crates/horizon-client-render/src/gfx/ray_lights.rs` | `rebuild_timings` | timing |
| `crates/horizon-client-render/src/gfx/resident.rs` | `column_walk_speed` | timing, not a check |
| `crates/horizon-client-render/src/gfx/resident.rs` | `tight_bounds_benchmark` | benchmark |
| `crates/horizon-client-render/src/gfx/weather.rs` | `weather_shader_uvs_match_legacy_bits` | requires a Vulkan/Metal/DX12 adapter |
| `crates/horizon-client-render/src/level_loading.rs` | `styled_loading_overlay_blends_both_logo_halves_on_gpu` | requires a software Vulkan adapter |
| `crates/horizon-client-render/src/light.rs` | `benchmark_light_chunk` | benchmark |
| `crates/horizon-client-render/src/light.rs` | `benchmark_worker_light_results` | microbenchmark; run with --ignored --nocapture |
| `crates/horizon-client-render/src/light.rs` | `relight_bench` | bare |
| `crates/horizon-client-render/src/light.rs` | `relight_single_block_bench` | bare |
| `crates/horizon-client-render/src/menu_blur.rs` | `without_room_the_menu_is_not_blurred_and_the_next_screen_blurs` | requires a Vulkan/Metal/DX12 adapter |
| `crates/horizon-client-render/src/mesher/leaf_culling.rs` | `mask_build_benchmark` | microbenchmark; run with --ignored --nocapture |
| `crates/horizon-client-render/src/mesher/reuse_tests.rs` | `benchmark_padded_reuse` | opt-in scratch microbenchmark; run with --nocapture --test-threads=1 |
| `crates/horizon-client-render/src/mesher/tint_tests.rs` | `colormap_tint_cost` | timing, not a check |
| `crates/horizon-client-render/src/mesher/visibility_tests.rs` | `visibility_benchmark` | opt-in microbenchmark: cargo test --profile fast ... visibility_benchmark -- --ignored --exact --noc |
| `crates/horizon-client-render/src/packs/cache.rs` | `benchmark_real_resource_root` | requires prepared resources and real pack paths in environment |
| `crates/horizon-client-render/src/particles/tick_bench.rs` | `particle_tick_cost` | a measurement, not a check |
| `crates/horizon-client-render/src/streaming.rs` | `cover_cost` | bare |
| `crates/horizon-client-render/src/streaming.rs` | `generation_scan_benchmark` | reproducible actual generation scheduler benchmark; run with --ignored --nocapture |
| `crates/horizon-client-render/src/streaming/forced_cover.rs` | `forced_cover_cost` | timings; run with --release --ignored --nocapture |
| `crates/horizon-client-render/tests/it/atomic_member_values.rs` | `reads_of_atomic_members_see_the_atomic_updates` | requires a host GPU; run with --ignored --nocapture |
| `crates/horizon-client-render/tests/it/fragment_output_components.rs` | `component_qualified_outputs_write_their_own_channels` | requires a host GPU; run with --ignored --nocapture |
| `crates/horizon-client-render/tests/it/sunrise_shader.rs` | `sunrise_sectors_match_reference_on_real_gpu` | requires a host GPU; run with --ignored --nocapture |
| `crates/horizon-client-render/tests/it/texture_matrix.rs` | `texture_matrix_is_the_identity_in_the_vertex_stage_and_zero_in_the_fragment_stage` | requires a host GPU; run with --ignored --nocapture |
| `crates/horizon-client-render/tests/it/uniform_initial_render.rs` | `authored_defaults_render_and_runtime_values_override_including_zero` | requires a host GPU; run with --ignored --nocapture |
| `crates/horizon-client-render/tests/world_view_slots.rs` | `world_view_slot_delivers_only_drawable_requests` | requires a Vulkan/Metal/DX12 adapter |
| `crates/horizon-client/src/arrows_client_tests.rs` | `client_arrow_parity_fixture` | run by client-arrow differential harness |
| `crates/horizon-client/src/crafting.rs` | `cook_cost` | bare |
| `crates/horizon-client/src/entities.rs` | `obstacle_grid_beats_scanning_every_box_for_a_big_farm` | timing |
| `crates/horizon-client/src/entity_nbt/equipment_tests.rs` | `write_fixtures` | writes the fixtures; run with HORIZON_WRITE_FIXTURES=1 on the codec to record |
| `crates/horizon-client/src/game/administration/functions/typed_state_range_tests.rs` | `loaded_pack_direction_ranges_keep_full_and_filtered_domains` | needs prepared resources, actual pack and scratch homes/cwd |
| `crates/horizon-client/src/game/administration/functions/typed_state_range_tests.rs` | `loaded_pack_state_ranges_match_typed_controls` | needs prepared resources, actual pack and scratch homes/cwd |
| `crates/horizon-client/src/game/blocks/maps/save_tests.rs` | `saved_map_codec_fixture` | run through tools/test_map_saved_data_parity.py |
| `crates/horizon-client/src/game/blocks/tests/portal_cooldown_tests.rs` | `portal_contact_and_waiting_handoff_match_vanilla_counters` | needs explicit HORIZON_TEST_RESOURCES and HORIZON_PORTAL_REFERENCE |
| `crates/horizon-client/src/game/blocks/tests/portal_persistence_tests.rs` | `live_and_saved_portal_counters_follow_runtime_and_data_updates` | needs explicit HORIZON_TEST_RESOURCES and HORIZON_PORTAL_REFERENCE |
| `crates/horizon-client/src/game/creatures/mob_islands.rs` | `a_fast_mob_joins_only_the_herds_its_bound_reaches` | needs the upstream-parallel-mobs feature and prepared resources |
| `crates/horizon-client/src/game/creatures/mob_islands.rs` | `a_fox_eating_chorus_fruit_joins_the_herd_below` | needs the upstream-parallel-mobs feature and prepared resources |
| `crates/horizon-client/src/game/creatures/mob_islands.rs` | `a_pet_teleports_to_its_owner_while_a_far_herd_ticks_apart` | needs the upstream-parallel-mobs feature and prepared resources |
| `crates/horizon-client/src/game/creatures/mob_islands.rs` | `a_raid_shares_one_group_beside_a_herd` | needs the upstream-parallel-mobs feature and prepared resources |
| `crates/horizon-client/src/game/creatures/mob_islands.rs` | `actual_reaches_cover_links_villages_and_bounded_moves` | needs the upstream-parallel-mobs feature and prepared resources |
| `crates/horizon-client/src/game/creatures/mob_islands.rs` | `foreign_lookup_observes_serial_visibility_and_unwind` | needs the upstream-parallel-mobs feature and prepared resources |
| `crates/horizon-client/src/game/creatures/mob_islands.rs` | `islands_tick_their_mobs_as_one_thread_does` | needs the upstream-parallel-mobs feature and prepared resources |
| `crates/horizon-client/src/game/creatures/mob_islands.rs` | `mobs_on_their_own_random_leave_the_level_stream_alone` | needs the upstream-parallel-mobs feature and prepared resources |
| `crates/horizon-client/src/game/creatures/mob_islands.rs` | `moved_riders_use_loaded_and_ticking_state_at_their_turn` | needs the upstream-parallel-mobs feature and prepared resources |
| `crates/horizon-client/src/game/creatures/mob_islands.rs` | `startup_and_turn_failures_release_lanes_and_preserve_payload` | needs the upstream-parallel-mobs feature and prepared resources |
| `crates/horizon-client/src/game/creatures/mob_islands.rs` | `verification_detects_snapshot_and_gaussian_only_differences` | needs the upstream-parallel-mobs feature and prepared resources |
| `crates/horizon-client/src/game/creatures/mob_islands.rs` | `villagers_on_their_own_random_tick_in_groups_as_serial` | needs the upstream-parallel-mobs feature and prepared resources |
| `crates/horizon-client/src/game/creatures/prep.rs` | `preparation_refreshes_climbing_and_nearest_after_a_move` | needs the upstream-parallel-mobs feature and prepared resources |
| `crates/horizon-client/src/game/entities/explosion.rs` | `explosion_items_parity_fixture` | requires prepared resources; tools/test_explosion_items_parity.py |
| `crates/horizon-client/src/game/entities/minecarts/cart_cost_bench.rs` | `tick_carts_with_many_parked_carts` | a timing, needs prepared resources in HORIZON_TEST_RESOURCES |
| `crates/horizon-client/src/game/interface/entity_model_loading_tests.rs` | `entity_model_document_benchmark` | opt-in benchmark; requires ENTITY_MODEL_BENCH_DOCUMENT |
| `crates/horizon-client/src/game/interface/tests/stat_award_tests.rs` | `wasm_real_break_and_jump_rewrite_awards` | needs HORIZON_TEST_RESOURCES, HORIZON_WASM_FIXTURE and HORIZON_WASM_STD; build with horizon-mod-wasm |
| `crates/horizon-client/src/game/items/fishing.rs` | `breeze_hook_parity_fixture` | run by tools/test_breeze_hook_parity.py |
| `crates/horizon-client/src/game/items/fishing.rs` | `fishing_retrieve_reference` | requires prepared resources and the vanilla fishing reference |
| `crates/horizon-client/src/game/items/interaction_click_parity_tests.rs` | `a_click_on_a_server_interaction_consumes_like_vanilla` | parity harness: tools/test_interaction_click_parity.py runs it |
| `crates/horizon-client/src/game/items/potions.rs` | `actual_arrow_contents_match_pinned_methods` | explicit HORIZON_TEST_RESOURCES and isolated potion oracle input/output |
| `crates/horizon-client/src/game/items/special_attack_fixture.rs` | `special_attack_cases_without_world_startup` | needs prepared resources and HORIZON_SPECIAL_ATTACK_CASES=INPUT,OUTPUT |
| `crates/horizon-client/src/game/mobs/dragon/tests.rs` | `dragon_render_parity_fixture` | bare |
| `crates/horizon-client/src/game/mobs/natural_spawning/parallel.rs` | `the_second_of_two_proposals_over_a_players_cap_is_dropped` | needs the upstream-parallel-mobs feature and prepared resources |
| `crates/horizon-client/src/game/mobs/natural_spawning/parallel.rs` | `the_spawns_are_the_same_in_any_number_of_lanes` | needs the upstream-parallel-mobs feature and prepared resources |
| `crates/horizon-client/src/game/modding/attachment_instruction_bench.rs` | `attachment_instruction_count` | callgrind fixture; needs HORIZON_TEST_RESOURCES |
| `crates/horizon-client/src/game/modding/block_entity_part_state_tests.rs` | `native_and_compiled_wasm_part_state_count_ticks` | needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD |
| `crates/horizon-client/src/game/modding/block_entity_tick_items_bench_tests.rs` | `unscoped_item_entity_reads` | measurement; needs prepared resources in HORIZON_TEST_RESOURCES |
| `crates/horizon-client/src/game/modding/block_entity_tick_reply_tests.rs` | `native_and_compiled_wasm_tick_reply_matrix` | needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD |
| `crates/horizon-client/src/game/modding/mod_api_host.rs` | `attachment_entity_read_bench` | manual attachment scaling benchmark; needs HORIZON_TEST_RESOURCES |
| `crates/horizon-client/src/game/modding/mod_registry_entries_tests.rs` | `a_compiled_guests_mod_registry_reads_like_the_games` | needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD |
| `crates/horizon-client/src/game/modding/model_data_wasm_tests.rs` | `a_compiled_guests_model_data_reaches_the_store_the_models_and_the_light` | needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD |
| `crates/horizon-client/src/game/modding/native_block_entity_item_tests.rs` | `timing_container_moves_beside_saved_data` | needs prepared resources in HORIZON_TEST_RESOURCES; runs in an isolated scratch process |
| `crates/horizon-client/src/game/modding/native_block_entity_item_tests.rs` | `timing_storage_against_items_across_barrel_cells` | needs prepared resources in HORIZON_TEST_RESOURCES; runs in an isolated scratch process |
| `crates/horizon-client/src/game/modding/native_goal_ticks/native_goal_ticks_tests.rs` | `mod_goal_tick_cost` | cost probe |
| `crates/horizon-client/src/game/modding/native_live_holder_tests.rs` | `thousand_live_block_entity_ticks` | measurement; needs HORIZON_TEST_RESOURCES and HORIZON_LIVE_BENCH=none|trivial|write |
| `crates/horizon-client/src/game/modding/native_recipes.rs` | `craft_cost` | a benchmark: run it in release with HORIZON_TEST_RESOURCES |
| `crates/horizon-client/src/game/modding/native_server.rs` | `fakes_acting_each_tick_cost` | timing |
| `crates/horizon-client/src/game/modding/native_server/wasm_selector_tests.rs` | `wasm_selectors_resolve_in_game_and_refuse_before_guest_dispatch` | needs HORIZON_TEST_RESOURCES, HORIZON_WASM_FIXTURE and HORIZON_WASM_STD built from this tree |
| `crates/horizon-client/src/game/modding/native_server/wasm_selector_tests.rs` | `wasm_server_tick_messages_reach_dedicated_game` | needs HORIZON_TEST_RESOURCES, HORIZON_WASM_FIXTURE and HORIZON_WASM_STD built from this tree |
| `crates/horizon-client/src/game/modding/payload_transport/config_tests.rs` | `a_compiled_guests_configuration_task_holds_the_client_until_it_answers` | needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD |
| `crates/horizon-client/src/game/modding/payload_transport/wasm_config_tests.rs` | `compiled_guest_runs_on_configuration_connection_thread` | requires prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD |
| `crates/horizon-client/src/game/modding/payload_transport/wasm_tests.rs` | `compiled_guest_runs_in_actual_game_roots` | requires prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD |
| `crates/horizon-client/src/game/modding/permission_wasm_tests.rs` | `a_compiled_guests_permission_handler_answers_when_selected` | needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD |
| `crates/horizon-client/src/game/modding/registration_capability_coverage_wasm_tests.rs` | `compiled_guest_reads_game_coverage_during_registration` | requires prepared HORIZON_TEST_RESOURCES and rebuilt HORIZON_WASM_FIXTURE/HORIZON_WASM_STD |
| `crates/horizon-client/src/game/native_hooks/add_hit_effects_tests.rs` | `a_compiled_guests_part_replaces_its_blocks_hit_and_destroy_particles` | needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD |
| `crates/horizon-client/src/game/native_hooks/armor_layer_texture_tests.rs` | `a_compiled_guests_part_draws_its_armor_layer_with_another_texture` | needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD |
| `crates/horizon-client/src/game/native_hooks/armor_layer_tint_tests.rs` | `a_compiled_guests_part_recolours_its_armor_layers` | needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD |
| `crates/horizon-client/src/game/native_hooks/effect_hud_icon_tests.rs` | `a_compiled_guest_draws_its_effects_hud_icon_in_place` | needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD |
| `crates/horizon-client/src/game/native_hooks/math/tests.rs` | `compiled_wasm_math_profile_import_matches_actual_game_host` | needs HORIZON_TEST_RESOURCES, HORIZON_WASM_FIXTURE and HORIZON_WASM_STD built from this tree |
| `crates/horizon-client/src/game/native_hooks/play_break_sound_tests.rs` | `a_compiled_guests_part_replaces_its_blocks_break_sound` | needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD |
| `crates/horizon-client/src/game/native_hooks/runtime_environment/tests.rs` | `native_and_wasm_process_environment_in_registration_and_game_hosts` | requires prepared HORIZON_TEST_RESOURCES and rebuilt HORIZON_WASM_FIXTURE/HORIZON_WASM_STD |
| `crates/horizon-client/src/game/native_hooks/should_bob_as_entity_tests.rs` | `a_compiled_guests_part_keeps_its_dropped_item_still_and_single` | needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD |
| `crates/horizon-client/src/game/network/remote/interaction_event_wasm_tests.rs` | `wasm_interaction_shared_matrix` | needs HORIZON_TEST_RESOURCES, HORIZON_WASM_FIXTURE and HORIZON_WASM_STD; build with horizon-mod-wasm |
| `crates/horizon-client/src/game/network/remote/movement_input_tests.rs` | `wasm_movement_input_keys_axes_and_sprint` | needs HORIZON_TEST_RESOURCES, HORIZON_WASM_FIXTURE and HORIZON_WASM_STD |
| `crates/horizon-client/src/game/network/remote/player_world_edge_parity_tests.rs` | `a_tick_from_the_world_edge_lands_like_vanilla` | parity harness: tools/test_player_tick_world_edge_parity.py runs it |
| `crates/horizon-client/src/game/network/remote_mob_data.rs` | `mob_air_parity_fixture` | run by tools/test_mob_air_parity.py |
| `crates/horizon-client/src/game/network/remote_mob_data.rs` | `raider_celebration_parity_fixture` | run by tools/test_raider_celebration_parity.py |
| `crates/horizon-client/src/game/network/remote_vehicles.rs` | `steering_mount_control_matches_vanilla` | requires prepared resources and the vanilla mount-control reference |
| `crates/horizon-client/src/game/world/end/gateway_cooldown_tests.rs` | `gateway_counters_match_actual_vanilla_methods` | needs explicit HORIZON_TEST_RESOURCES and HORIZON_PORTAL_REFERENCE |
| `crates/horizon-client/src/game/world/levels.rs` | `an_old_chunk_saves_the_heights_its_new_neighbour_calculated` | needs HORIZON_TEST_RESOURCES, a scratch HORIZON_HOME and the constructed H077_OLD_WORLD |
| `crates/horizon-client/src/game/world/levels.rs` | `features_write_a_full_neighbour_only_through_its_sections` | needs HORIZON_TEST_RESOURCES, a scratch HORIZON_HOME and the constructed H077_OLD_WORLD |
| `crates/horizon-client/src/game/world/levels.rs` | `the_overworld_cache_holds_the_edge_chunks_calculated_heights` | needs HORIZON_TEST_RESOURCES, a scratch HORIZON_HOME and the constructed H077_OLD_WORLD |
| `crates/horizon-client/src/item_render/glint_tests.rs` | `external_item_atlas_oracle` | requires an independently generated pinned vanilla atlas JSON and matching resources |
| `crates/horizon-client/src/lan/entity/send_bench.rs` | `tracker_send_benchmark` | performance measurement; requires HORIZON_SEND_BENCH=1 on an idle machine |
| `crates/horizon-client/src/lan/hub/tests.rs` | `requeue_cost` | bare |
| `crates/horizon-client/src/lan/hub/tests/block_send_bench.rs` | `block_fanout_benchmark` | timing |
| `crates/horizon-client/src/mobs.rs` | `lookup_cost` | bare |
| `crates/horizon-client/src/mobs.rs` | `push_cost` | bare |
| `crates/horizon-client/src/mobs.rs` | `sensor_cost` | bare |
| `crates/horizon-client/src/mobs.rs` | `spawn_box_cost` | bare |
| `crates/horizon-client/src/mobs.rs` | `teams_cost` | bare |
| `crates/horizon-client/src/mobs/ai.rs` | `collision_cap_cost` | bare |
| `crates/horizon-client/src/mobs/dragon_contacts.rs` | `contact_transcript` | writes the vanilla parity transcript |
| `crates/horizon-client/src/mobs/leash.rs` | `happy_ghast_leash_dispatch_matches_vanilla` | requires HORIZON_TEST_RESOURCES and the vanilla Happy Ghast leash reference |
| `crates/horizon-client/src/mobs/living_tests.rs` | `living_jump_power_respects_honey_block_and_jump_boost` | requires prepared vanilla resources; run explicitly with --ignored |
| `crates/horizon-client/src/mobs/render.rs` | `benchmark_mob_farm_geometry` | manual benchmark; needs the prepared resources |
| `crates/horizon-client/src/mobs/seen_grid.rs` | `bench_dense_farm` | bare |
| `crates/horizon-client/src/mobs/shulker_space_tests.rs` | `shulker_space_parity_fixture` | run by tools/test_shulker_space_parity.py |
| `crates/horizon-client/src/mobs/villager_brain.rs` | `vanilla_bed_poi_states` | requires the vanilla bed POI oracle output |
| `crates/horizon-client/src/mobs/villager_brain/reputation_witness_tests.rs` | `witnesses_use_sensor_candidates_radius_invisibility_and_cached_results` | requires explicit prepared resources and vanilla oracle output |
| `crates/horizon-client/src/mobs/villager_farming_tests.rs` | `vanilla_farming_classification_matches_the_oracle` | tools/test_villager_farming_parity.py supplies the vanilla oracle |
| `crates/horizon-client/src/raw_payloads/wasm_tests.rs` | `compiled_guest_observes_physical_provider_pressure` | requires compiled HORIZON_WASM_FIXTURE and HORIZON_WASM_STD |
| `crates/horizon-client/src/save/block_entity_cache_tests.rs` | `bench_repeated_block_entity_saves` | a measurement, not a check |
| `crates/horizon-client/src/save/compression_bench.rs` | `bench_chunk_compression_speedup` | a measurement, not a check |
| `crates/horizon-client/src/save/far_census.rs` | `far_floating_cells_per_level` | requires prepared data and a save (see the module docs) |
| `crates/horizon-client/src/save/loot_tests.rs` | `opened_loot_parity_fixture` | run by tools/test_opened_loot_parity.py |
| `crates/horizon-client/src/ticket_levels.rs` | `levels_cost` | bare |
| `crates/horizon-core/src/paletted/tests.rs` | `benchmark_pack` | microbenchmark; run with --ignored --nocapture |
| `crates/horizon-core/src/paletted/tests.rs` | `benchmark_pack_and_unpack_widths` | microbenchmark; run with --ignored --nocapture |
| `crates/horizon-core/src/paletted/tests.rs` | `benchmark_palette_ids` | microbenchmark; run with --ignored --nocapture |
| `crates/horizon-core/src/paletted/tests.rs` | `benchmark_unpack` | microbenchmark; run with --ignored --nocapture |
| `crates/horizon-core/src/random/positional.rs` | `benchmark_legacy_positional_at` | benchmark |
| `crates/horizon-items/src/item_data.rs` | `benchmark_decode_components` | microbenchmark; run with --ignored --nocapture |
| `crates/horizon-mod-api-gen/src/patch.rs` | `refusal_census` | measurement: prints the census |
| `crates/horizon-mod-api-gen/src/patch.rs` | `write_patch_crate` | manual: writes a patch crate |
| `crates/horizon-mod-api/tests/dispatch_benchmark.rs` | `subscriber_tick_benchmark` | optimized hot-hook microbenchmark |
| `crates/horizon-mod-package/src/holder/game_entry.rs` | `write_missing_registration_actor` | fixture writer subprocess only |
| `crates/horizon-mod-vocab/src/hooks_tests.rs` | `subscriber_tick_benchmark` | optimized hot-hook microbenchmark |
| `crates/horizon-mod-wasm/src/module_cache_tests.rs` | `measure_child_compile` | local child measurement; set HORIZON_CACHE_BENCH_WASM |
| `crates/horizon-mod-wasm/src/module_cache_tests.rs` | `measure_compile_and_cached_load` | local timing measurement; set HORIZON_CACHE_BENCH_WASM |
| `crates/horizon-mod-wasm/src/module_cache_tests.rs` | `measure_serialized_sizes` | local size measurement; set HORIZON_CACHE_SIZE_MODULES |
| `crates/horizon-mod-wasm/src/runtime_tests.rs` | `guest_input_pool_stays_flat_for_100k_no_import_calls` | requires shared std and the real noop fixture |
| `crates/horizon-mod-wasm/tests/bench.rs` | `block_entity_ticks` | measurement; requires a built fixture and shared std |
| `crates/horizon-mod-wasm/tests/bench.rs` | `empty_subscribed_listener` | measurement; requires a built fixture and shared std |
| `crates/horizon-mod-wasm/tests/capability_registration.rs` | `compiled_guest_capability_registration_order_and_proxy_metadata` | needs HORIZON_WASM_FIXTURE and HORIZON_WASM_STD built by wasm-mods |
| `crates/horizon-mod-wasm/tests/capability_registration.rs` | `compiled_guest_proxy_false_then_true_refuses_registration` | needs HORIZON_WASM_FIXTURE and HORIZON_WASM_STD built by wasm-mods |
| `crates/horizon-mod-wasm/tests/capability_registration.rs` | `compiled_guest_proxy_true_then_false_refuses_registration` | needs HORIZON_WASM_FIXTURE and HORIZON_WASM_STD built by wasm-mods |
| `crates/horizon-mod-wasm/tests/listener_outputs.rs` | `generated_mixed_outputs_cross_real_guest_boundary` | needs HORIZON_WASM_MIXED_OUTPUT_FIXTURE and HORIZON_WASM_STD built by wasm-mods |
| `crates/horizon-mod-wasm/tests/real_member.rs` | `dump_members` | needs HORIZON_WASM_STD or HORIZON_WASM_FIXTURE_RAW; prints a member's sections |
| `crates/horizon-mod-wasm/tests/real_member.rs` | `real_member` | needs HORIZON_WASM_FIXTURE and HORIZON_WASM_STD, which the wasm-mods workflow builds |
| `crates/horizon-mod-wasm/tests/selector_commands.rs` | `real_wasm_command_listener_receives_ordered_selector_handles` | requires HORIZON_WASM_FIXTURE and HORIZON_WASM_STD built from this tree |
| `crates/horizon-mod-wasm/tests/self_refusal.rs` | `real_member_self_refusal` | needs HORIZON_WASM_FIXTURE and HORIZON_WASM_STD, built by wasm-mods |
| `crates/horizon-mod-wasm/tests/strict_math.rs` | `compiled_guest_strict_math_matches_literal_jdk_vectors` | requires HORIZON_WASM_FIXTURE and HORIZON_WASM_STD built from this tree |
| `crates/horizon-perf/tests/it/pacing_fixture.rs` | `the_committed_pacing_fixture_lists_its_slow_frames_slowest_first_with_the_ring_from_before_the_capture` | rewrites tests/fixtures/pacing_slow_frames.hzperf |
| `crates/horizon-perf/tests/it/pacing_fixture.rs` | `write_the_pacing_fixture` | rewrites tests/fixtures/pacing_slow_frames.hzperf |
| `crates/horizon-protocol/src/connection.rs` | `packet_decoder_in_memory_microbenchmark` | manual release-mode microbenchmark |
| `crates/horizon-server/src/service.rs` | `windows_task_installs_without_elevation` | creates a scheduled task on this computer |
| `crates/horizon-shaders/tests/it/real_packs.rs` | `real_packs_read` | needs HORIZON_TEST_SHADER_PACKS |
| `crates/horizon-telemetry/src/payload.rs` | `the_item_describes_this_machine_and_leaves_the_gpu_to_the_game` | bare |
| `crates/horizon-telemetry/src/payload.rs` | `what_this_machine_sends` | bare |
| `crates/horizon-threads/src/sampler/tests.rs` | `handler_cost_per_sample` | measurement: cargo test -p horizon-threads --release handler_cost -- --ignored --nocapture |
| `crates/horizon-threads/src/sampler/tests.rs` | `unwind_cost_per_sample` | measurement: cargo test -p horizon-threads --release unwind_cost -- --ignored --nocapture |
| `crates/horizon-threads/src/work/tests.rs` | `store_cost` | measurement: cargo test -p horizon-threads --release store_cost -- --ignored --nocapture |
| `crates/horizon-world/src/chunk/tests.rs` | `benchmark_paletted_container_baseline` | headless palette baseline; run with --ignored --nocapture |
| `crates/horizon-world/src/chunk/tests.rs` | `benchmark_section_get_set` | microbenchmark; run with --ignored --nocapture |
| `crates/horizon-world/src/level/fluids.rs` | `benchmark_lava_flood` | headless lava scene; run with --ignored --nocapture |
| `crates/horizon-world/src/worldgen/terrain.rs` | `benchmark_fill_noise` | benchmark |
| `crates/horizon-world/tests/it/world_io.rs` | `benchmark_saving_into_a_full_region` | microbenchmark; run with --ignored --nocapture |
| `launcher/src/account/tests.rs` | `long_secrets_split_into_keychain_sized_pieces` | writes to the OS keychain |
| `launcher/src/account/tests.rs` | `secrets_file_writer` | a child process of processes_sharing_the_secrets_file_lose_nothing |
| `launcher/src/account/tests.rs` | `system_keychain_keeps_long_secrets` | writes to the OS keychain |
| `launcher/src/backend/release_loading_tests.rs` | `benchmark_shared_startup_response` | local release-loading benchmark; run explicitly with --ignored --nocapture |
| `launcher/src/browser/tests.rs` | `live_modrinth_search_pick_and_download` | needs the network |
| `launcher/src/cull.rs` | `desktop_list_renders_the_viewport_after_scrollbar_jumps` | requires an interactive desktop and graphics adapter |
| `launcher/src/loaders/forge_install_tests.rs` | `a_real_installer_installs` | bare |
| `launcher/src/loaders/tests.rs` | `the_real_loaders_install` | bare |
| `launcher/src/native_mods/api.rs` | `wrapper_owns_holder_marker` | daily: starts rustc |
| `launcher/src/native_mods/registry_compile.rs` | `real_sdk_registry_compile` | requires an explicitly prepared private SDK, mod and launcher executable |
| `launcher/src/pictures.rs` | `a_32k_screenshot_is_read_in_little_memory` | slow soak: 2 GiB of pixels; run with --ignored --nocapture |
| `launcher/src/rust_toolchain.rs` | `managed_arm64_toolchain_builds_the_game` | downloads the managed Windows ARM64 toolchain and builds Horizon |
| `launcher/src/storage/inventory.rs` | `allocated_forty_gib_cleanup_proof` | manual allocated 40 GiB proof; requires HORIZON_EVICTION_PROOF_ROOT in checkout scratch |
| `launcher/src/telemetry.rs` | `official_count_follows_the_srv_record` | asks the live official server |
| `launcher/tests/startup.rs` | `cli_settings_work_with_one_mib_process_stack` | the Windows launcher-processes job runs it by name |
| `launcher/tests/startup.rs` | `hardware_probes_run_hidden_after_the_first_frame` | requires an interactive Windows desktop and graphics adapter |

### Hooks whose doc claims behaviour no test checks (92)

Hooks without behaviour evidence whose doc comment is longer than 160 characters (it describes engine behaviour: what is read where, what is dropped, what cancel does), longest doc first; top 60 shown with the first claim sentence.

| Hook | Now | Doc length | First claim |
| --- | ---: | ---: | ---: |
| `crafting_recipe_choice` | dispatch | 1817 | `choice` arrives as 0, the first match, vanilla's; set it to the index of the recipe to make. |
| `player_handshake` | dispatch | 1201 | `host` is the server address string the client sent, with whatever a proxy put after the first NUL (a Bedrock bridge's encrypted player data, Forge's marker); change it and the rest of the login and ` |
| `sign_changed` | none | 1024 | `pos` in `dimension`, the `front` or back side, and the four `lines` as written, plain text with the formatting codes still in (vanilla strips them afterwards). |
| `register_face_hiding` | none | 924 | Blocks that hide faces of their neighbours, by rule (NeoForge's `IBlockExtension. |
| `player_login` | dispatch | 846 | Set `cancel` to refuse them: they are disconnected with `reason` (a plain "Disconnected" if it is left unset) and nothing else of the join (the join message, `player_logged_in`) happens. |
| `menu_slot_take` | none | 836 | onTake`: a click took `taken` out of slot `slot` of the menu `player` has open (`menu` its type, `pos` the block it is of, none for an ender chest, a trade or a mod's own menu). |
| `update_shape` | dispatch | 821 | An authoritative server is about to compute the state the block `state` at `pos` takes now that its neighbour in `direction` is `neighbour` (`BlockBehaviour. |
| `map_decorations` | dispatch | 776 | Push `MapDecoration`s (an atlas sprite, a position in half map pixels, a rotation, and whether it shows in a frame and on the screen like vanilla's markers do); they are drawn after the vanilla ones w |
| `item_crafted` | dispatch | 771 | A player took a crafting grid's result (`ResultSlot.onTake`, NeoForge's `PlayerEvent.ItemCraftedEvent`): `player` is the player's uuid, `recipe` the recipe the  |
| `vehicle_moved` | none | 764 | A boat or minecart (`kind`, `minecraft:oak_boat`) moved since the last tick (`VehicleMoveEvent`): `from` and `to` are its positions, heard after the tick moved  |
| `use_duration` | dispatch | 719 | getUseDuration` of `stack`, in ticks: `duration` arrives with vanilla's (a consumable's time, 72000 for a shield, a spear, a bow, 0 for an item with no use over time). |
| `hanging_place` | none | 717 | A server player places a hanging entity: an item frame (`minecraft:item_frame`, `minecraft:glow_item_frame`), a painting (`minecraft:painting`) or a leash knot (`minecraft:leash_knot`, when a lead is  |
| `tnt_primed` | none | 692 | Set `cancel` and it is not primed: a TNT block stays where it is (one that fire or a signal had already taken out is put back, without a block update), a dispenser's TNT item stays in it. |
| `hurt_camera` | none | 689 | `strength` starts at the player's Damage Tilt setting; multiply it to scale the damage tilt. |
| `player_stays_on_ground_surface` | dispatch | 686 | isStayingOnGroundSurface`, vanilla: the shift key is down). |
| `register_face_hiders` | none | 669 | Native `hidesNeighborFace` and `supportsExternalFaceHiding` for blocks (see `docs/design/mod-api/model-data. |
| `register_block_tint_sources` | dispatch | 665 | The tint sources of blocks (NeoForge's `RegisterColorHandlersEvent. |
| `get_enchantment_level_for` | dispatch | 663 | `GetEnchantmentLevelForEvent`: the same enchantment-level read as `get_enchantment_level`, but only asked when the caller knows who wears or holds the stack. |
| `register_render_pipelines` | dispatch | 656 | An id outside the mod's namespaces, one an earlier registration took are logged with the mod and dropped. |
| `entity_outline` | dispatch | 656 | isCurrentlyGlowing` and `getTeamColor`, what Fabric's and NeoForge's glowing and team colour overrides change). |
| `permissions_changed` | none | 654 | Set `cancel` and the list keeps the old level. |
| `player_start_tracking` | dispatch | 642 | addPairing`): `player` (`name`) is now sent `entity` (its ID, `uuid` its UUID, `kind` its type, `minecraft:zombie`) and its changes. |
| `register_particle_providers` | none | 640 | The code-defined particle providers of a mod's own particle types (NeoForge's `RegisterParticleProvidersEvent`): `register(name, provider)`, and every particle  |
| `mod_slot_will_change` | dispatch | 640 | A mod's own equipment slot is about to change: the cancellable moment, before the mod writes its stack. |
| `render_arm` | none | 636 | `draw`'s pose stack starts at the arm model's origin, in blocks, posed as vanilla's arm is (with any `render_hand`), lit with the light at the eyes; add geometry with `native_draw_cube`, `native_draw_ |
| `player_load_from_file` | dispatch | 631 | dat` has been read and applied, and they are not placed in a level yet. |
| `recipes_received` | dispatch | 630 | The server's recipes of `recipe_types` arrived (NeoForge's `RecipesReceivedEvent`): from now on the recipe helpers (`native_recipes`, `native_recipes_of_type`)  |
| `register_model_selectors` | none | 624 | Native selectors that pick a block's models from its position's model data (NeoForge's `BlockStateModel. |
| `enchant_effect` | none | 620 | A `minecraft:post_attack` effect of a mod's own kind, on a mob a player's weapon hit: the entry says `enchanted` attacker and `affected` victim, its `requiremen |
| `can_player_sleep` | dispatch | 612 | A server player tries to sleep in the bed whose head is at `pos` (NeoForge's `CanPlayerSleepEvent`, vanilla's `ServerPlayer. |
| `player_totem` | none | 608 | A totem of undying saved the server player `player` (`name`): their hurt would have killed them and the totem held in either hand fired (`LivingEntity.checkTote |
| `can_survive` | dispatch | 599 | canSurvive`), before the block answers it: as it is placed (`BlockItem. |
| `mod_container_viewers` | dispatch | 580 | The number of players with the mod container at `pos` of `dimension` open went from `previous` to `viewers` (vanilla's `ContainerOpenersCounter`, as a barrel keeps it): 0 to more than 0 is `onOpen`, b |
| `client_information_updated` | dispatch | 572 | NeoForge's `ClientInformationUpdatedEvent`: a server player's client sent new client information (language, view distance, chat, skin parts, main hand, filterin |
| `register_special_model_renderer` | dispatch | 563 | A later registration of a type replaces the earlier one, vanilla's types included, and the log names both mods. |
| `item_smelted` | dispatch | 558 | checkTakeAchievements` ran for a server player at a furnace, blast furnace or smoker's result slot: `player` is their UUID and `player_entity_id` their network id; `stack` and `amount_removed` are wha |
| `bounce_on` | dispatch | 536 | An entity bounced off a block state this part is attached to (`Block. |
| `register_color_resolvers` | none | 535 | The colour resolvers block tints blend over the biomes around a block (NeoForge's `RegisterColorHandlersEvent. |
| `player_stop_tracking` | dispatch | 517 | removePairing`): it went out of range, left the level or died, or `player` (`name`) left, changed level or respawned, which stops everything they tracked. |
| `music_layers` | dispatch | 514 | A layer eases to a new volume over up to two seconds, and one left out fades out and stops; layers that first appear in the same tick start together, so list every stem of a piece from the start, the  |
| `export_ended` | dispatch | 511 | A graceful stop reports `Finished`; an interrupted export on world exit or disconnect reports `Failed`. |
| `mod_slot_changed` | dispatch | 506 | The fields are `mod_slot_will_change`'s without `cancel`: `holder`, `slot`, `index`, `cosmetic`, `old`, `new` and `source`, the caller's own hint about why (`equip`, `unequip`, `reload`, `death` are t |
| `container_mouse_input_pre` | dispatch | 505 | Real mouse input on an open non-creative container screen, after the matching read-only screen Pre hook let it through and before the screen handles it. |
| `player_spawn_phantoms` | dispatch | 504 | `result` starts empty, meaning `Default` (skylight and sea level check); `Allow` skips that check and `Deny` stops the attempt. |
| `configure_main_render_target` | none | 478 | When any mod asks for it the main depth attachment gains a stencil aspect; with no request nothing changes, in format or cost. |
| `mob_effect_expired` | dispatch | 453 | Expired`, vanilla `LivingEntity. |
| `register_particle_groups` | none | 448 | An id in vanilla's namespace, not of that form, or registered already is logged and left out. |
| `player_item_smithed` | none | 435 | `PlayerEvent.ItemSmithedEvent`: a server player took `result` from a smithing table (`SmithingMenu.onTake`, or `onQuickCraft` for a shift-click): `player` is th |
| `register_client_commands` | dispatch | 423 | Asked when a connection starts and again when the server sends its own tree, so the chat box colours, completes and lists them as the game's own; a name the game already has keeps that command's behav |
| `chat_history_capacity` | dispatch | 423 | Each keeps up to the same number of entries. |
| `may_place_on` | dispatch | 416 | mayPlaceOn` for the plant `state` on `ground` at `ground_pos`, before the plant answers it: the blocks a mod plant (one whose template is a vanilla plant, such as a crop) can stand on. |
| `register_json_animation_types` | dispatch | 413 | An id in vanilla's namespace, not of that form, or registered already as the same kind is logged and left out. |
| `enchantment_level_set` | none | 413 | Change `level` to change the offer; a level below `row + 1` offers nothing, as vanilla's. |
| `menu_extra_data` | none | 411 | Block `block` at `pos` opens its mod menu type `menu` for server player `player`: set `data` to hand the menu's screen bytes of your own (a machine's tier, mode or recipes), up to 32 KiB, which the cl |
| `framerate_limit` | dispatch | 411 | A mod may lower `limit`, as Dynamic FPS does for a window in the background: Horizon keeps the lower of its own limit and the mod's, and ignores values below 1. |
| `add_section_geometry` | none | 405 | Extra geometry in chunk section meshes (NeoForge's `AddSectionGeometryEvent`): `register(renderer)` adds the mod's own `SectionGeometry`, which the mesher asks  |
| `difficulty_changed` | none | 399 | It is vanilla's `MinecraftServer. |
| `player_destroy_item` | dispatch | 391 | The item `item` of the server player `player` (`name`) broke in `slot` (`mainhand`, `offhand`, `head`, `chest`, `legs`, `feet`, `body` or `saddle`): `LivingEnti |
| `shader_params` | none | 389 | The values native mods hand their shader packs in this frame, `partial` ticks past the last tick (0 to 1): a pack's WGSL reads them as `frame. |
| `scheduled_task` | none | 388 | A task a mod scheduled with `schedule_task` is due, at the start of the server tick it was due on, after `server_tick`'s start phase, in the order the tasks wer |

### Named APIs that do not exist in the code

Checked against `crates/horizon-mod-vocab` (hooks, host, parts) and every identifier in `crates/**.rs`. A `Part::method` also has to match the hook's declared scope.

**Event rows whose listed hook is not a declared hook: 0**

**Part methods named but not found: 0**

**Part methods named on the wrong Part type: 0**

**`Host::method` named but not found: 0**

**`hooks/<file>.rs` named but not found: 0**

**snake_case identifiers named in a Covered row that appear nowhere in the code: 0**

**Covered rows whose Horizon cell names no hook, host or Part method (data fields, handles or prose): 0**

