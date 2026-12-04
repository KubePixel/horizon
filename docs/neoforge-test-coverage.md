# NeoForge test coverage

What is tested of everything Horizon answers from NeoForge. Generated: `python tools/neoforge_test_coverage.py` (static analysis of test sources, nothing is run). Machine-readable: [neoforge-test-coverage.tsv](neoforge-test-coverage.tsv). Work packages that close the gaps: [design/mod-api/test-packages/](design/mod-api/test-packages/).

## How evidence is classified

A test is a `#[test]` fn, `#[ignore = "daily"]` ones included (flagged below when ignored for another reason). A test is evidence for a hook when its body or test-only file region names `fire_<hook>`, `native_<hook>`, `HookId::<Hook>`, a listener `fn <hook>(&self ...)`, a `.<hook>(` call or `"<hook>"`; or when its file defines the listener and installs mod parts (`via_file`, at most 6 listeners per file). Host and Registrar methods match on `.method(` calls.

- `behaviour`: engine-crate test, a mod listener (or the hook id) in play, and an assertion that is not only about a call counter.
- `dispatch`: the route is reached but the engine's behaviour is not asserted: wire-layout and wasm loopback tests, tests in mod-API plumbing crates (`horizon-mod-vocab/api/api-gen/wasm/package/...`), counter-only assertions, tests without assertions.
- `none`: no test names the route. An event, row or system takes the best strength of its routes; a row naming no resolvable API is `none`.
- All 896 hooks also have a generated dispatch fixture (`crates/horizon-mod-api-gen/dispatch-tests`, stubs compile and dispatch); it is a baseline and not counted.
- Limits: a hook exercised only through a generic helper that names no hook shows as `none`; data fields and systems are matched by name patterns and are coarse; client vs server comes from the test body (`with_client_game`, `LoopSide::Client`, client-only crates), not from the hook.

Tests scanned: 22821 `#[test]` fns in 3867 files (1028 wasm, 21793 native, 4073 client-side).

## Totals

| Units | Count | behaviour | dispatch | none | behaviour % |
| --- | ---: | ---: | ---: | ---: | ---: |
| hooks (all declared) | 917 | 442 | 165 | 310 | 48% |
| NeoForge events | 379 | 218 | 70 | 91 | 58% |
| extension rows (Covered) | 394 | 217 | 53 | 124 | 55% |
| parity systems | 47 | 42 | 3 | 2 | 89% |

Events: 389 total, 10 "not needed" are excluded above. Extension rows: Covered rows of the page (394 including the 56 state mirrors). Systems: parity rows that name a pattern; rows that only point at the event and extension tables are left out.

### Native vs wasm, client vs server

| Units with behaviour evidence | native | wasm | client | server | native-only (no wasm at all) | wasm-only |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| hooks (all declared) | 421 | 107 | 142 | 362 | 419 | 29 |
| NeoForge events | 213 | 55 | 93 | 170 | 198 | 12 |
| extension rows (Covered) | 213 | 49 | 61 | 195 | 182 | 5 |
| parity systems | 42 | 16 | 25 | 42 | 19 | 0 |

Hooks declared `side = "both"`: 124; with a client-side test of any kind: 36; with behaviour on the client: 20; server behaviour: 67.

## By area

Counts are behaviour / dispatch / none. Hook areas come from the hook's scope and name keywords (heuristic, first matching rule); extension rows from their interface; events from their first route.

| Area | hooks | events | extension rows | systems |
| --- | ---: | ---: | ---: | ---: |
| commands | 7/1/2 | 2/3/2 | 4/0/0 | 2/0/0 |
| menus | 19/3/18 | 5/0/3 | 4/0/0 | 1/1/0 |
| block entities | 20/5/6 | 2/0/0 | 8/0/1 | - |
| fluids | 15/6/10 | 7/0/1 | 11/0/7 | 3/0/0 |
| networking | 5/2/1 | 2/4/1 | 1/0/7 | 1/1/1 |
| registries | 15/17/6 | 13/13/5 | 11/0/11 | 2/0/0 |
| lifecycle | 11/3/3 | 8/2/1 | - | 1/0/0 |
| client rendering | 89/19/38 | 55/7/30 | 31/8/13 | 12/0/0 |
| players | 36/13/69 | 23/7/16 | 5/0/4 | 1/0/0 |
| living | 40/20/35 | 23/10/12 | 6/5/2 | 4/0/0 |
| entities | 44/6/20 | 21/3/4 | 20/3/11 | - |
| items | 25/17/18 | 12/8/3 | 41/18/23 | 1/0/0 |
| blocks | 30/17/32 | 7/3/3 | 69/19/36 | 0/0/1 |
| data | 15/6/3 | 9/2/1 | 2/0/0 | 11/1/0 |
| world | 14/3/4 | 9/2/2 | 4/0/9 | 1/0/0 |
| other | 57/27/45 | 20/6/7 | - | 2/0/0 |

### commands

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `PermissionsChangedEvent` | event | none | none | none | 0 | permissions_changed |
| `RegisterClientCommandsEvent` | event | none | none | none | 0 | register_client_commands |
| `EntityTeleportEvent.TeleportCommand` | event | dispatch | dispatch | none | 10 | teleport_command |
| `PermissionGatherEvent.Handler` | event | dispatch | dispatch | none | 1 | register_permission_handler |
| `PermissionGatherEvent.Nodes` | event | dispatch | dispatch | none | 1 | register_permission_node |
| `CommandEvent` | event | behaviour | behaviour | behaviour | 12 | player_command |
| `Commands (`RegisterCommandsEvent`, client commands, argument types)` | system | behaviour | behaviour | none | 4 | register_commands|client_commands|command_argument |
| `ICommandSourceExtension.getGameProfile()` | extension | behaviour | behaviour | behaviour | 179 | player_profile,player |
| `ICommandSourceStackExtension.getAdvancement(Identifier)` | extension | behaviour | none | behaviour | 1 | advancement |
| `ICommandSourceStackExtension.getScoreboard()` | extension | behaviour | behaviour | behaviour | 8 | team |
| `ICommandSourceStackExtension.getSourceProfile()` | extension | behaviour | behaviour | behaviour | 3 | player_profile |
| `Permissions (`PermissionAPI`)` | system | behaviour | behaviour | behaviour | 32 | permission |
| `RegisterCommandsEvent` | event | behaviour | behaviour | behaviour | 13 | register_commands |

### menus

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `PlayerSwitchHotbarSlotEvent.Post` | event | none | none | none | 0 | player_switch_hotbar_slot_post |
| `PlayerSwitchHotbarSlotEvent.Pre` | event | none | none | none | 0 | player_switch_hotbar_slot_pre |
| `RegisterMenuScreensEvent` | event | none | none | none | 0 | menu_screen |
| `Built-in registries (`DeferredRegister`: blocks, items, entities, BEs, menus, sounds, particles, effects…)` | system | dispatch | dispatch | dispatch | 7 | registrar|register_(block|item|entity|menu|sound|particle|effect)|decl |
| `Client extensions: effects (visibility, HUD and inventory icons)` | system | behaviour | behaviour | behaviour | 5 | effect_hud|effect_icon|client_mob_effect|effect_visib |
| `IMenuProviderExtension.shouldTriggerClientSideContainerClosingOnOpen()` | extension | behaviour | behaviour | none | 2 | player_open_mod_menu |
| `IMenuProviderExtension.writeClientSideData(AbstractContainerMenu, RegistryFriendlyByteBuf)` | extension | behaviour | behaviour | none | 2 | player_open_mod_menu |
| `IMenuProviderExtension.writeClientSideData(ServerPlayer, AbstractContainerMenu, RegistryFriendlyByteBuf)` | extension | behaviour | behaviour | none | 2 | player_open_mod_menu,menu_extra_data |
| `IMenuTypeExtension.create(windowId, inventory, buffer)` | extension | behaviour | behaviour | none | 1 | menu_client_open |
| `PlayerContainerEvent` | event | behaviour | behaviour | behaviour | 21 | menu_closed,player_container_close,player_container_open |
| `PlayerContainerEvent.Close` | event | behaviour | behaviour | behaviour | 13 | menu_closed,player_container_close |
| `PlayerContainerEvent.Open` | event | behaviour | behaviour | behaviour | 8 | player_container_open |
| `RegisterRecipeBookSearchCategoriesEvent` | event | behaviour | behaviour | none | 5 | recipe_book_categories |
| `ScreenEvent.RenderInventoryMobEffects` | event | behaviour | behaviour | none | 2 | screen_render_inventory_mob_effects |

### block entities

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `IBlockEntityExtension.getPersistentData()` | extension | none | none | none | 0 | - |
| `BlockEntityTypeAddBlocksEvent` | event | behaviour | behaviour | none | 2 | block_entity_type_add_blocks |
| `EntityRenderersEvent.RegisterRenderers` | event | behaviour | behaviour | dispatch | 5 | block_entity_submit,register_entity_renderers |
| `IBlockEntityExtension.applyStructureRotation(mirror, rotation)` | extension | behaviour | behaviour | behaviour | 432 | block_entity_type,block |
| `IBlockEntityExtension.getModelData()` | extension | behaviour | behaviour | none | 2 | block_model_data |
| `IBlockEntityExtension.handleUpdateTag(input)` | extension | behaviour | behaviour | none | 1 | block_entity_receive_tag |
| `IBlockEntityExtension.invalidateCapabilities()` | extension | behaviour | behaviour | dispatch | 35 | levels |
| `IBlockEntityExtension.onChunkUnloaded()` | extension | behaviour | behaviour | none | 2 | on_chunk_unloaded |
| `IBlockEntityExtension.onDataPacket(connection, input)` | extension | behaviour | behaviour | dispatch | 4 | block_entity_receive_tag,block_entity_data_received |
| `IBlockEntityExtension.onLoad()` | extension | behaviour | behaviour | dispatch | 4 | block_entity_on_load |
| `IBlockEntityExtension.requestModelDataUpdate()` | extension | behaviour | behaviour | none | 3 | request_model_data_update |

### fluids

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `BlockEvent.FluidPlaceBlockEvent` | event | none | none | none | 0 | fluid_place_block |
| `IFluidExtension.canExtinguish(state, level, pos)` | extension | none | none | none | 0 | - |
| `IFluidExtension.canHydrate(state, level, pos, farmland)` | extension | none | none | none | 0 | - |
| `IFluidExtension.supportsBoating(state, boat)` | extension | none | none | none | 0 | - |
| `IFluidStateExtension.canExtinguish(BlockGetter, BlockPos)` | extension | none | none | none | 0 | - |
| `IFluidStateExtension.canHydrate(BlockGetter, BlockState, BlockPos)` | extension | none | none | none | 0 | - |
| `IFluidStateExtension.getBlockPathType(BlockGetter, BlockPos, Mob, boolean)` | extension | none | none | none | 0 | - |
| `IFluidStateExtension.supportsBoating(AbstractBoat)` | extension | none | none | none | 0 | - |
| `Capabilities (item / fluid / energy on blocks, entities, items)` | system | behaviour | behaviour | dispatch | 67 | capabilit |
| `Client extensions: fluids (textures, tint, fog)` | system | behaviour | behaviour | none | 19 | fluid_model|fluid.*fog |
| `CreateFluidSourceEvent` | event | behaviour | behaviour | none | 1 | create_fluid_source |
| `Fluid types (`FluidType`)` | system | behaviour | behaviour | dispatch | 211 | fluid_type|fluid_file|fluid |
| `FluidTooltipEvent` | event | behaviour | behaviour | none | 2 | fluid_tooltip |
| `IBucketPickupExtension.getPickupSound(BlockState)` | extension | behaviour | behaviour | none | 54 | bucket_pickup_sound,tags,fluid_pickup_sound,fluid |
| `IFluidExtension.appendHoverText(stack, context, display, lines, flag)` | extension | behaviour | behaviour | none | 3 | fluid_hover_text,fluid_tooltip |
| `IFluidExtension.canConvertToSource(state, level, pos)` | extension | behaviour | behaviour | none | 3 | fluid_rules,create_fluid_source |
| `IFluidExtension.getAdjacentBlockPathType(state, level, pos, mob, pathType)` | extension | behaviour | behaviour | none | 1 | adjacent_block_path_type |
| `IFluidExtension.getBlockPathType(state, level, pos, mob, canFloat)` | extension | behaviour | behaviour | none | 2 | block_path_type |
| `IFluidExtension.getExplosionResistance(state, level, pos, explosion)` | extension | behaviour | behaviour | dispatch | 10 | explosion_resistance |
| `IFluidExtension.getFluidType()` | extension | behaviour | behaviour | none | 8 | fluid_states,type_properties |
| `IFluidStateExtension.canConvertToSource(ServerLevel, BlockPos)` | extension | behaviour | behaviour | none | 2 | fluid_rules |
| `IFluidStateExtension.getAdjacentBlockPathType(BlockGetter, BlockPos, Mob, PathType)` | extension | behaviour | behaviour | none | 1 | adjacent_block_path_type |
| `IFluidStateExtension.getExplosionResistance(BlockGetter, BlockPos, Explosion)` | extension | behaviour | behaviour | dispatch | 10 | explosion_resistance |
| `IFluidStateExtension.getFluidType()` | extension | behaviour | behaviour | none | 8 | fluid_states,type_properties |
| `RegisterCauldronFluidContentEvent` | event | behaviour | behaviour | none | 2 | register_cauldron_fluid_content |
| `RegisterCauldronInteractionEvent.Dispatcher` | event | behaviour | behaviour | none | 4 | register_cauldron_interaction |
| `RegisterCauldronInteractionEvent.Interaction` | event | behaviour | behaviour | none | 4 | register_cauldron_interaction |
| `RegisterClientExtensionsEvent` | event | behaviour | behaviour | none | 32 | fluid |
| `RegisterFluidModelsEvent` | event | behaviour | behaviour | none | 3 | register_fluid_models |

### networking

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `Config (`ModConfigSpec`, sync to client)` | system | none | none | none | 0 | mod_config|config_sync|configspec|mod_configs |
| `IServerChunkCacheExtension.sendToTrackingPlayers(Entity, CustomPacketPayload)` | extension | none | none | none | 0 | send_tracking_entity |
| `IServerChunkCacheExtension.sendToTrackingPlayersAndSelf(Entity, CustomPacketPayload)` | extension | none | none | none | 0 | send_tracking_entity_and_self |
| `IServerCommonPacketListenerExtension.send(CustomPacketPayload)` | extension | none | none | none | 0 | - |
| `IServerCommonPacketListenerExtension.send(CustomPacketPayload, ChannelFutureListener)` | extension | none | none | none | 0 | - |
| `IServerConfigurationPacketListenerExtension.finishCurrentTask(ConfigurationTask.Type)` | extension | none | none | none | 0 | finish_configuration_task |
| `IServerGamePacketListenerExtension.sendBundled(CustomPacketPayload...)` | extension | none | none | none | 0 | - |
| `IServerGamePacketListenerExtension.sendBundled(Iterable<CustomPacketPayload>)` | extension | none | none | none | 0 | - |
| `RegisterRpcSchemaEvent` | event | none | none | none | 0 | rpc_method |
| `Configuration tasks` | system | dispatch | dispatch | dispatch | 3 | configuration_task|config_task |
| `PlayerNegotiationEvent` | event | dispatch | dispatch | none | 1 | player_login |
| `RegisterClientPayloadHandlersEvent` | event | dispatch | dispatch | none | 12 | payload_handlers |
| `RegisterConfigurationTasksEvent` | event | dispatch | dispatch | none | 1 | register_configuration_task |
| `RegisterPayloadHandlersEvent` | event | dispatch | dispatch | none | 12 | payload_handlers |
| `IServerCommonPacketListenerExtension.send(Packet<?>, ChannelFutureListener)` | extension | behaviour | behaviour | behaviour | 176 | player_send_packet,player |
| `ModMismatchEvent` | event | behaviour | behaviour | none | 8 | mod_mismatch |
| `Networking (`RegisterPayloadHandlersEvent`)` | system | behaviour | behaviour | dispatch | 199 | payload |
| `OnDatapackSyncEvent` | event | behaviour | behaviour | behaviour | 4 | datapack_sync |

### registries

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `IFriendlyByteBufExtension.readArray(IntFunction<T[]>, StreamDecoder<? super FriendlyByteBuf, T>)` | extension | none | none | none | 0 | - |
| `IFriendlyByteBufExtension.readMap(StreamDecoder<? super FriendlyByteBuf, K>, BiFunction<FriendlyByteBuf, K, V>)` | extension | none | none | none | 0 | - |
| `IFriendlyByteBufExtension.writeByte(byte)` | extension | none | none | none | 0 | - |
| `IFriendlyByteBufExtension.writeMap(Map<K, V>, StreamEncoder<? super FriendlyByteBuf, K>, TriConsumer<FriendlyByteBuf, K, V>)` | extension | none | none | none | 0 | - |
| `IHolderExtension.getKey()` | extension | none | none | none | 0 | - |
| `IHolderExtension.key()` | extension | none | none | none | 0 | - |
| `IHolderExtension.keyOrNull()` | extension | none | none | none | 0 | - |
| `IRegistryExtension.addAlias(Identifier, Identifier)` | extension | none | none | none | 0 | add_registry_alias |
| `IRegistryExtension.getId(Identifier)` | extension | none | none | none | 0 | registry_protocol_id |
| `IRegistryExtension.getId(ResourceKey<T>)` | extension | none | none | none | 0 | registry_protocol_id |
| `IRegistryExtension.getKeyOrNull(T)` | extension | none | none | none | 0 | - |
| `ModifyRegistriesEvent` | event | none | none | none | 0 | add_registry_alias |
| `NewRegistryEvent` | event | none | none | none | 0 | - |
| `RegisterColorHandlersEvent.ColorResolvers` | event | none | none | none | 0 | register_color_resolvers |
| `RegisterParticleGroupsEvent` | event | none | none | none | 0 | register_particle_groups |
| `RegisterParticleProvidersEvent` | event | none | none | none | 0 | register_particle_providers |
| `EntityAttributeCreationEvent` | event | dispatch | dispatch | none | 3 | declare_entity_attributes |
| `InitializeClientRegistriesEvent` | event | dispatch | dispatch | none | 2 | declare_mod_registry |
| `RegisterColorHandlersEvent.BlockTintSources` | event | dispatch | dispatch | none | 1 | register_block_tint_sources |
| `RegisterEntitySpectatorShadersEvent` | event | dispatch | dispatch | none | 1 | register_entity_spectator_shaders |
| `RegisterGameTestsEvent` | event | dispatch | dispatch | none | 1 | register_game_tests |
| `RegisterGuiLayersEvent` | event | dispatch | dispatch | none | 1 | register_gui_layers |
| `RegisterItemModelsEvent` | event | dispatch | dispatch | none | 3 | register_item_models |
| `RegisterJsonAnimationTypesEvent` | event | dispatch | dispatch | dispatch | 2 | register_json_animation_types |
| `RegisterKeyMappingsEvent` | event | dispatch | dispatch | none | 3 | register_key_mapping |
| `RegisterPresetEditorsEvent` | event | dispatch | dispatch | none | 1 | register_preset_editors |
| `RegisterRenderPipelinesEvent` | event | dispatch | dispatch | dispatch | 2 | register_render_pipelines |
| `RegisterSpawnPlacementsEvent` | event | dispatch | dispatch | none | 2 | declare_spawn_placement |
| `RegisterSpecialModelRendererEvent` | event | dispatch | none | dispatch | 1 | register_special_model_renderer |
| `Custom registries (`NewRegistryEvent`)` | system | behaviour | behaviour | behaviour | 19 | mod_registr|declare_mod_registry|modregistry |
| `Datapack registries` | system | behaviour | behaviour | none | 33 | datapack_registr |
| `EntityRenderersEvent.AddLayers` | event | behaviour | behaviour | dispatch | 4 | register_entity_layers |
| `EntityRenderersEvent.RegisterLayerDefinitions` | event | behaviour | behaviour | none | 1 | register_layer_definitions |
| `IFriendlyByteBufExtension.writeArray(T[], StreamEncoder<? super FriendlyByteBuf, T>)` | extension | behaviour | behaviour | behaviour | 556 | items |
| `IHolderLookupProviderExtension.holder(ResourceKey<T>)` | extension | behaviour | behaviour | behaviour | 5 | registry_entry |
| `IHolderLookupProviderExtension.holderOrThrow(ResourceKey<T>)` | extension | behaviour | behaviour | behaviour | 5 | registry_entry |
| `IHolderSetExtension.addInvalidationListener(Runnable)` | extension | behaviour | behaviour | none | 8 | tags_changed,tags_updated |
| `IRegistryExtension.addCallback(Class<C>, C)` | extension | behaviour | behaviour | none | 1 | registry_entry_sealed |
| `IRegistryExtension.addCallback(RegistryCallback<T>)` | extension | behaviour | behaviour | none | 1 | registry_entry_sealed |
| `IRegistryExtension.containsValue(T)` | extension | behaviour | behaviour | behaviour | 5 | registry_entry |
| `IRegistryExtension.getDataMap(DataMapType<T, A>)` | extension | behaviour | behaviour | dispatch | 5 | data_map_value,data_map_entries |
| `IRegistryExtension.getMaxId()` | extension | behaviour | behaviour | behaviour | 5 | registry_entries,registry_protocol_id |
| `IRegistryExtension.resolve(Identifier)` | extension | behaviour | behaviour | behaviour | 5 | registry_entry |
| `IRegistryExtension.resolve(ResourceKey<T>)` | extension | behaviour | behaviour | behaviour | 5 | registry_entry |
| `ModelEvent.RegisterLoaders` | event | behaviour | behaviour | none | 2 | register_model_loaders |
| `NewDatapackRegistryEvent` | event | behaviour | behaviour | none | 3 | declare_datapack_registry |
| `RegisterBlockModelsEvent` | event | behaviour | behaviour | none | 2 | register_model_loaders |
| `RegisterBlockStateModels` | event | behaviour | behaviour | none | 2 | register_block_state_models |
| `RegisterCustomEnvironmentEffectRendererEvent` | event | behaviour | behaviour | none | 2 | register_environment_effect_renderers,render_environment_effect |
| `RegisterFeatureRenderersEvent` | event | behaviour | behaviour | none | 2 | register_feature_renderers,render_features |
| `RegisterPictureInPictureRenderersEvent` | event | behaviour | behaviour | none | 4 | register_picture_in_picture_renderers,render_picture_in_picture |
| `RegisterSpriteSourcesEvent` | event | behaviour | behaviour | none | 2 | register_sprite_sources |
| `RegisterTextureAtlasesEvent` | event | behaviour | behaviour | none | 2 | register_texture_atlases |
| `RegisterTicketControllersEvent` | event | behaviour | behaviour | none | 4 | register_ticket_controller |
| `RegisterTooltipAppendersEvent` | event | behaviour | behaviour | none | 2 | register_tooltip_appender |

### lifecycle

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `LevelEvent.Save` | event | none | none | none | 0 | level_save |
| `LevelEvent.Load` | event | dispatch | dispatch | dispatch | 9 | level_load,client_level_load |
| `LevelEvent.Unload` | event | dispatch | dispatch | none | 1 | level_unload,client_level_unload |
| `AddClientReloadListenersEvent` | event | behaviour | behaviour | none | 5 | add_client_reload_listeners |
| `AddPackFindersEvent` | event | behaviour | behaviour | behaviour | 23 | data_pack_files,add_pack_finders |
| `AddServerReloadListenersEvent` | event | behaviour | behaviour | behaviour | 7 | add_server_reload_listeners |
| `Load phases (construct, common setup, load complete, IMC)` | system | behaviour | behaviour | none | 4 | load_phase|common_setup|load_complete|imc|first_server_reload |
| `ServerTickEvent.Post` | event | behaviour | behaviour | dispatch | 12 | server_tick |
| `ServerTickEvent.Pre` | event | behaviour | behaviour | dispatch | 12 | server_tick |
| `TagsUpdatedEvent` | event | behaviour | behaviour | none | 7 | tags_updated |
| `TagsUpdatedEvent.ClientPacketReceived` | event | behaviour | behaviour | none | 7 | tags_updated |
| `TagsUpdatedEvent.ServerDataLoad` | event | behaviour | behaviour | none | 7 | tags_updated |

### client rendering

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ClientChatEvent` | event | none | none | none | 0 | client_chat |
| `ClientPauseChangeEvent.Post` | event | none | none | none | 0 | client_pause_change_post |
| `ClientPauseChangeEvent.Pre` | event | none | none | none | 0 | client_pause_change_pre |
| `ClientPlayerChangeGameTypeEvent` | event | none | none | none | 0 | client_player_change_game_type |
| `ClientPlayerNetworkEvent.Clone` | event | none | none | none | 0 | client_player_clone |
| `ClientPlayerNetworkEvent.LoggingIn` | event | none | none | none | 0 | client_player_logging_in |
| `ClientPlayerNetworkEvent.LoggingOut` | event | none | none | none | 0 | client_player_logging_out,client_disconnecting |
| `ConfigureMainRenderTargetEvent` | event | none | none | none | 0 | configure_main_render_target |
| `EntityRenderersEvent.CreateSkullModels` | event | none | none | none | 0 | create_skull_models |
| `ExtractBlockScreenEffectEvent` | event | none | none | none | 0 | - |
| `IBlockEntityRendererExtension.getRenderBoundingBox(T)` | extension | none | none | none | 0 | block_entity_render_bounding_box |
| `IClientFluidTypeExtensions.getRenderOverlayTexture(Minecraft)` | extension | none | none | none | 0 | - |
| `IClientFluidTypeExtensions.modifyFogColor(Camera, float, ClientLevel, int, float, Vector4f)` | extension | none | none | none | 0 | compute_fog_color |
| `IClientMobEffectExtensions.isVisibleInGui(MobEffectInstance)` | extension | none | none | none | 0 | - |
| `IClientMobEffectExtensions.isVisibleInInventory(MobEffectInstance)` | extension | none | none | none | 0 | - |
| `IItemPropertiesExtensions.component(Supplier<? extends DataComponentType<T>>, T)` | extension | none | none | none | 0 | - |
| `IKeyMappingExtension.getDefaultKeyModifier()` | extension | none | none | none | 0 | - |
| `IKeyMappingExtension.getDisplayName()` | extension | none | none | none | 0 | - |
| `IKeyMappingExtension.getKey()` | extension | none | none | none | 0 | - |
| `IKeyMappingExtension.getKeyConflictContext()` | extension | none | none | none | 0 | - |
| `IKeyMappingExtension.setToDefault()` | extension | none | none | none | 0 | set_keybind |
| `IMinecraftApiExtension.server()` | extension | none | none | none | 0 | rpc_method,call_with_server |
| `IMinecraftServerExtension.getSessionData()` | extension | none | none | none | 0 | - |
| `RenderArmEvent` | event | none | none | none | 0 | render_arm |
| `RenderItemInFrameEvent` | event | none | none | none | 0 | render_item_in_frame |
| `RenderNameTagEvent.CanRender` | event | none | none | none | 0 | render_name_tag |
| `RenderNameTagEvent.DoRender` | event | none | none | none | 0 | render_name_tag |
| `ScreenEvent.CharacterTyped.Post` | event | none | none | none | 0 | screen_char_typed_post |
| `ScreenEvent.KeyPressed.Post` | event | none | none | none | 0 | screen_key_pressed_post |
| `ScreenEvent.KeyReleased.Post` | event | none | none | none | 0 | screen_key_released_post |
| `ScreenEvent.KeyReleased.Pre` | event | none | none | none | 0 | screen_key_released_pre |
| `ScreenEvent.MouseButtonPressed.Post` | event | none | none | none | 0 | screen_mouse_button_pressed_post |
| `ScreenEvent.MouseButtonPressed.Pre` | event | none | none | none | 0 | screen_mouse_button_pressed_pre |
| `ScreenEvent.MouseButtonReleased.Post` | event | none | none | none | 0 | screen_mouse_button_released_post |
| `ScreenEvent.MouseButtonReleased.Pre` | event | none | none | none | 0 | screen_mouse_button_released_pre |
| `ScreenEvent.MouseDragged.Post` | event | none | none | none | 0 | screen_mouse_dragged_post |
| `ScreenEvent.MouseDragged.Pre` | event | none | none | none | 0 | screen_mouse_dragged_pre |
| `ScreenEvent.MouseScrolled.Post` | event | none | none | none | 0 | screen_mouse_scrolled_post |
| `ScreenEvent.MouseScrolled.Pre` | event | none | none | none | 0 | screen_mouse_scrolled_pre |
| `ScreenEvent.Preedit.Post` | event | none | none | none | 0 | screen_preedit_post |
| `ScreenEvent.Preedit.Pre` | event | none | none | none | 0 | screen_preedit_pre |
| `ScreenshotEvent` | event | none | none | none | 0 | screenshot |
| `ViewportEvent.ComputeFogColor` | event | none | none | none | 0 | compute_fog_color |
| `CalculateDetachedCameraDistanceEvent` | event | dispatch | dispatch | none | 1 | camera_distance |
| `ClientInformationUpdatedEvent` | event | dispatch | dispatch | none | 1 | client_information_updated |
| `ClientStartedEvent` | event | dispatch | dispatch | none | 1 | client_started |
| `ClientTickEvent.Post` | event | dispatch | dispatch | dispatch | 2 | client_tick_post |
| `ExtractLevelRenderStateEvent` | event | dispatch | dispatch | none | 1 | extract_level_render_state |
| `IClientBlockExtensions.playBreakSound(BlockState, Level, BlockPos)` | extension | dispatch | dispatch | dispatch | 3 | play_break_sound |
| `IClientFluidTypeExtensions.modifyFogRender(Camera, FogEnvironment, float, float, FogData)` | extension | dispatch | dispatch | none | 1 | render_fog |
| `IClientItemExtensions.getArmorTexture(ItemStack, EquipmentClientInfo.LayerType, EquipmentClientInfo.Layer, Identifier)` | extension | dispatch | dispatch | dispatch | 2 | armor_layer_texture |
| `IClientItemExtensions.getScopeOverlayTexture(ItemStack)` | extension | dispatch | dispatch | none | 1 | scope_overlay_texture |
| `IKeyMappingExtension.hasKeyModifierConflict(KeyMapping)` | extension | dispatch | dispatch | none | 1 | has_key_modifier_conflict |
| `IRenderStateExtension.getRenderData(ContextKey<T>)` | extension | dispatch | dispatch | none | 1 | get_key |
| `IRenderStateExtension.getRenderDataOrDefault(ContextKey<T>, T)` | extension | dispatch | dispatch | none | 1 | get_key_or |
| `IRenderStateExtension.getRenderDataOrThrow(ContextKey<T>)` | extension | dispatch | dispatch | none | 1 | get_key_or_throw |
| `RenderLevelStageEvent.AfterLevel` | event | dispatch | dispatch | none | 5 | world_drawn |
| `ViewportEvent.RenderFog` | event | dispatch | dispatch | none | 1 | render_fog |
| `AddAttributeTooltipsEvent` | event | behaviour | behaviour | none | 1 | add_attribute_tooltips |
| `Block entity renderers` | system | behaviour | behaviour | none | 70 | block_entity_render|block_entity_draw |
| `Client extensions: armour (layer tint, texture, dye)` | system | behaviour | behaviour | behaviour | 5 | armor_layer|armor_tint |
| `Client extensions: blocks (hit and break particles, sounds)` | system | behaviour | behaviour | behaviour | 10 | hit_effects|break_particles|destroy_effects|hit_sound|break_sound |
| `Client extensions: items (arm pose, bob, spread, scope, first-person overlay, hand transform, font)` | system | behaviour | behaviour | behaviour | 44 | arm_pose|bob_as_entity|spread_as_entity|scope_overlay|first_person|han |
| `ClientChatReceivedEvent` | event | behaviour | behaviour | none | 2 | client_chat_received |
| `ClientChatReceivedEvent.Player` | event | behaviour | behaviour | none | 2 | client_chat_received |
| `ClientChatReceivedEvent.System` | event | behaviour | behaviour | none | 2 | client_chat_received |
| `ClientResourceLoadFinishedEvent` | event | behaviour | behaviour | none | 4 | client_resources_reloaded |
| `ClientStoppedEvent` | event | behaviour | behaviour | none | 1 | client_stopped |
| `ClientStoppingEvent` | event | behaviour | behaviour | none | 5 | client_stopping |
| `ClientTickEvent.Pre` | event | behaviour | behaviour | dispatch | 13 | client_tick_pre |
| `CustomizeGuiOverlayEvent.Chat` | event | behaviour | behaviour | none | 1 | customize_chat_overlay |
| `EffectParticleModificationEvent` | event | behaviour | none | behaviour | 1 | effect_particle_modification |
| `Entity renderers and layers` | system | behaviour | behaviour | dispatch | 52 | entity_render |
| `GUI layers` | system | behaviour | behaviour | none | 4 | gui_layer |
| `GatherEffectScreenTooltipsEvent` | event | behaviour | behaviour | none | 1 | gather_effect_screen_tooltips |
| `GatherSkippedAttributeTooltipsEvent` | event | behaviour | behaviour | none | 1 | gather_skipped_attribute_tooltips |
| `IClientBlockExtensions.addDestroyEffects(BlockState, Level, BlockPos, ParticleEngine)` | extension | behaviour | behaviour | behaviour | 2 | add_destroy_effects |
| `IClientBlockExtensions.addHitEffects(BlockState, Level, BlockPos, Direction, ParticleEngine)` | extension | behaviour | behaviour | behaviour | 2 | add_hit_effects |
| `IClientBlockExtensions.collectDynamicTintValues(BlockState, BlockAndTintGetter, BlockPos, IntList)` | extension | behaviour | behaviour | behaviour | 397 | block_dynamic_tint_values,collect_dynamic_tint_values,block,block_tint |
| `IClientBlockExtensions.getFogColor(BlockState, LevelReader, BlockPos, Entity, Vector3d, float)` | extension | behaviour | behaviour | none | 5 | block_fog_color |
| `IClientBlockExtensions.playHitSound(BlockState, Level, BlockPos, Direction, SoundManager)` | extension | behaviour | behaviour | dispatch | 2 | play_hit_sound |
| `IClientCommonPacketListenerExtension.disconnect(Component)` | extension | behaviour | behaviour | behaviour | 22 | disconnect |
| `IClientCommonPacketListenerExtension.send(CustomPacketPayload)` | extension | behaviour | behaviour | none | 1 | send_payload_to_server |
| `IClientFluidTypeExtensions.extractOverlay(Minecraft, LocalPlayer, PlayerRenderState, BlockPos, float)` | extension | behaviour | behaviour | none | 3 | block_screen_effect_draw |
| `IClientItemExtensions.applyForgeHandTransform(PoseStack, PlayerRenderState, HumanoidArm, ItemStack, float, float, float)` | extension | behaviour | behaviour | none | 5 | apply_hand_transform |
| `IClientItemExtensions.getArmPose(LivingEntity, InteractionHand, ItemStack)` | extension | behaviour | behaviour | none | 6 | get_arm_pose,arm_pose_transform |
| `IClientItemExtensions.getArmorLayerTintColor(ItemStack, EquipmentClientInfo.Layer, int, int)` | extension | behaviour | behaviour | behaviour | 2 | armor_layer_tint |
| `IClientItemExtensions.getDefaultDyeColor(ItemStack)` | extension | behaviour | behaviour | behaviour | 2 | armor_layer_tint |
| `IClientItemExtensions.getFont(ItemStack, IClientItemExtensions.FontContext)` | extension | behaviour | behaviour | none | 5 | item_font |
| `IClientItemExtensions.getGenericArmorModel(ItemStack, EquipmentClientInfo.LayerType, Model)` | extension | behaviour | behaviour | none | 2 | armor_model_submit |
| `IClientItemExtensions.getHumanoidArmorModel(ItemStack, EquipmentClientInfo.LayerType, Model)` | extension | behaviour | behaviour | none | 2 | armor_model_submit |
| `IClientItemExtensions.renderFirstPersonOverlay(ItemStack, EquipmentSlot, Player, GuiGraphicsExtractor, DeltaTracker)` | extension | behaviour | behaviour | none | 1 | first_person_overlay |
| `IClientItemExtensions.setupModelAnimations(LivingEntity, ItemStack, EquipmentSlot, Model, float, float, float, float, float, float)` | extension | behaviour | behaviour | none | 2 | armor_model_submit |
| `IClientItemExtensions.shouldBobAsEntity(ItemStack)` | extension | behaviour | behaviour | behaviour | 2 | should_bob_as_entity |
| `IClientItemExtensions.shouldSpreadAsEntity(ItemStack)` | extension | behaviour | behaviour | behaviour | 2 | should_spread_as_entity |
| `IClientMobEffectExtensions.extractHudIcon(MobEffectInstance, Hud, GuiGraphicsExtractor, int, int, int, int, int)` | extension | behaviour | behaviour | behaviour | 2 | effect_hud_icon |
| `IClientMobEffectExtensions.extractInventoryIcon(MobEffectInstance, AbstractContainerScreen<?>, GuiGraphicsExtractor, int, int, int, int, int)` | extension | behaviour | behaviour | none | 1 | effect_inventory_icon |
| `IClientMobEffectExtensions.extractInventoryText(MobEffectInstance, AbstractContainerScreen<?>, GuiGraphicsExtractor, int, int, int, int)` | extension | behaviour | behaviour | none | 1 | effect_inventory_text |
| `IClientPacketListenerExtension.getSessionData()` | extension | behaviour | behaviour | none | 3 | client_session_set,client_session_get,client_session_remove |
| `IFontExtension.ellipsize(FormattedText, int)` | extension | behaviour | behaviour | none | 1 | text_ellipsize |
| `IKeyMappingExtension.getKeyModifier()` | extension | behaviour | behaviour | none | 18 | modifiers |
| `IKeyMappingExtension.isActiveAndMatches(InputConstants.Key)` | extension | behaviour | behaviour | behaviour | 93 | key_active_and_matches,mod_id |
| `IKeyMappingExtension.isConflictContextAndModifierActive()` | extension | behaviour | behaviour | behaviour | 93 | key_active,mod_id |
| `IKeyMappingExtension.setKeyConflictContext(IKeyConflictContext)` | extension | behaviour | behaviour | behaviour | 93 | set_key_context,mod_id |
| `IKeyMappingExtension.setKeyModifierAndCode(KeyModifier, InputConstants.Key)` | extension | behaviour | behaviour | none | 18 | set_keybind,modifiers |
| `IMinecraftExtension.getLocale()` | extension | behaviour | none | behaviour | 1 | client_language |
| `IRenderStateExtension.setRenderData(ContextKey<T>, T)` | extension | behaviour | behaviour | none | 4 | set_key |
| `InputEvent.InteractionKeyMappingTriggered` | event | behaviour | behaviour | none | 19 | interaction_key_mapping_triggered,key_mapping_pre |
| `Item decorations and tooltips` | system | behaviour | behaviour | dispatch | 115 | item_decoration|tooltip |
| `ItemTooltipEvent` | event | behaviour | behaviour | dispatch | 27 | tooltip,item_tooltip |
| `Map decoration renderers` | system | behaviour | behaviour | none | 8 | map_decoration |
| `ModelEvent.BakingCompleted` | event | behaviour | behaviour | none | 3 | model_baking_completed |
| `ModelEvent.RegisterStandalone` | event | behaviour | behaviour | none | 3 | standalone_models |
| `Models (loaders, standalone, baking result)` | system | behaviour | behaviour | none | 18 | model_loader|standalone_model|bake_model|baking |
| `Particles (providers, groups)` | system | behaviour | behaviour | none | 2 | particle_provider|particle_group |
| `RegisterClientTooltipComponentFactoriesEvent` | event | behaviour | behaviour | none | 3 | tooltip_component,tooltip_component_draw |
| `RegisterColorHandlersEvent.ItemTintSources` | event | behaviour | behaviour | none | 5 | item_tint_source,register_item_tint_sources |
| `RegisterConditionalItemModelPropertyEvent` | event | behaviour | behaviour | none | 4 | item_model_property |
| `RegisterDebugRenderersEvent` | event | behaviour | behaviour | none | 2 | debug_renderer_draw,register_debug_renderers |
| `RegisterDimensionTransitionScreenEvent` | event | behaviour | behaviour | none | 3 | dimension_transition_screen_draw,register_dimension_transition_screen |
| `RegisterMapDecorationRenderersEvent` | event | behaviour | behaviour | none | 1 | map_decoration_draw |
| `RegisterRangeSelectItemModelPropertyEvent` | event | behaviour | behaviour | none | 4 | item_model_range_property,register_range_select_item_model_property |
| `RegisterRenderStateModifiersEvent` | event | behaviour | behaviour | none | 1 | extract_entity_render_state |
| `RegisterSelectItemModelPropertyEvent` | event | behaviour | behaviour | none | 3 | item_model_select_property |
| `Render pipelines and shaders` | system | behaviour | behaviour | none | 4 | render_pipeline|shader_param |
| `RenderFrameEvent.Post` | event | behaviour | behaviour | none | 4 | render_frame_post |
| `RenderFrameEvent.Pre` | event | behaviour | behaviour | dispatch | 6 | render_frame_pre |
| `RenderGuiEvent.Post` | event | behaviour | behaviour | dispatch | 6 | gui_render_post,render_gui_post |
| `RenderGuiEvent.Pre` | event | behaviour | behaviour | dispatch | 10 | render_gui_pre |
| `RenderGuiLayerEvent.Post` | event | behaviour | behaviour | none | 5 | gui_layer_post,gui_layer_draw |
| `RenderGuiLayerEvent.Pre` | event | behaviour | behaviour | none | 8 | health_hud,gui_layer_pre,gui_layer_draw |
| `RenderHandEvent` | event | behaviour | behaviour | none | 12 | render_hand,hand_drawn |
| `RenderLevelStageEvent.AfterOpaqueBlocks` | event | behaviour | behaviour | none | 15 | render_level_stage |
| `RenderLevelStageEvent.AfterOpaqueFeatures` | event | behaviour | behaviour | none | 15 | render_level_stage |
| `RenderLevelStageEvent.AfterSky` | event | behaviour | behaviour | none | 15 | render_level_stage |
| `RenderLevelStageEvent.AfterTranslucentBlocks` | event | behaviour | behaviour | none | 15 | render_level_stage |
| `RenderLevelStageEvent.AfterTranslucentFeatures` | event | behaviour | behaviour | none | 15 | render_level_stage |
| `RenderLevelStageEvent.AfterTranslucentParticles` | event | behaviour | behaviour | none | 15 | render_level_stage |
| `RenderLevelStageEvent.AfterWeather` | event | behaviour | behaviour | none | 15 | render_level_stage |
| `RenderLevelStageEvent.OitTranslucent` | event | behaviour | behaviour | none | 15 | render_level_stage |
| `RenderTooltipEvent.GatherComponents` | event | behaviour | behaviour | none | 2 | render_tooltip_gather_components |
| `RenderTooltipEvent.Pre` | event | behaviour | behaviour | none | 2 | render_tooltip_pre |
| `RenderTooltipEvent.Texture` | event | behaviour | behaviour | none | 2 | render_tooltip_texture |
| `ScreenEvent.CharacterTyped.Pre` | event | behaviour | behaviour | none | 1 | screen_char_typed_pre |
| `ScreenEvent.Closing` | event | behaviour | behaviour | none | 7 | screen_closing |
| `ScreenEvent.Init.Post` | event | behaviour | behaviour | none | 7 | screen_init_post |
| `ScreenEvent.Init.Pre` | event | behaviour | behaviour | none | 7 | screen_init_pre |
| `ScreenEvent.KeyPressed.Pre` | event | behaviour | behaviour | none | 5 | screen_key_pressed_pre |
| `ScreenEvent.Opening` | event | behaviour | behaviour | none | 16 | screen_opening |
| `ScreenEvent.Render.Background` | event | behaviour | behaviour | none | 3 | screen_render_background |
| `ScreenEvent.Render.Foreground` | event | behaviour | behaviour | none | 4 | screen_render_foreground |
| `ScreenEvent.Render.Post` | event | behaviour | behaviour | behaviour | 8 | screen_render_post |
| `ScreenEvent.Render.Pre` | event | behaviour | behaviour | behaviour | 9 | screen_render_pre,screen_transparent_background |
| `TextureAtlasStitchedEvent` | event | behaviour | behaviour | none | 8 | texture_atlas_stitched |
| `ViewportEvent.ComputeCameraAngles` | event | behaviour | behaviour | none | 4 | camera_shake,camera_pose,camera_roll |
| ``ModelData` (dynamic block models)` | system | behaviour | behaviour | behaviour | 19 | model_data |

### players

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `AdvancementEvent.AdvancementEarnEvent` | event | none | none | none | 0 | player_advancement_done |
| `CanPlayerSleepEvent` | event | none | none | none | 0 | can_player_sleep |
| `EntityTeleportEvent.SpreadPlayersCommand` | event | none | none | none | 0 | spread_players_teleport |
| `IPlayerListExtension.broadcast(Player, double, double, double, double, ResourceKey<Level>, CustomPacketPayload)` | extension | none | none | none | 0 | send_near |
| `IPlayerListExtension.broadcast(double, double, double, double, ResourceKey<Level>, CustomPacketPayload)` | extension | none | none | none | 0 | send_near |
| `IPlayerListExtension.broadcastAll(CustomPacketPayload)` | extension | none | none | none | 0 | send_to_all |
| `IPlayerListExtension.broadcastAll(CustomPacketPayload, ResourceKey<Level>)` | extension | none | none | none | 0 | send_in_level |
| `MobEffectEvent.Expired` | event | none | none | none | 0 | mob_effect_expired |
| `PlayerBrewedPotionEvent` | event | none | none | none | 0 | player_brewed_potion |
| `PlayerEnchantItemEvent` | event | none | none | none | 0 | player_enchant_item |
| `PlayerEvent.ItemSmithedEvent` | event | none | none | none | 0 | player_item_smithed |
| `PlayerEvent.LoadFromFile` | event | none | none | none | 0 | player_load_from_file |
| `PlayerEvent.PlayerChangedDimensionEvent` | event | none | none | none | 0 | player_changed_dimension |
| `PlayerEvent.StartTracking` | event | none | none | none | 0 | player_start_tracking |
| `PlayerEvent.StopTracking` | event | none | none | none | 0 | player_stop_tracking |
| `PlayerFlyableFallEvent` | event | none | none | none | 0 | player_flyable_fall |
| `PlayerRespawnPositionEvent` | event | none | none | none | 0 | player_respawn_position |
| `PlayerSpawnPhantomsEvent` | event | none | none | none | 0 | player_spawn_phantoms |
| `PlayerXpEvent.LevelChange` | event | none | none | none | 0 | player_xp_level_change |
| `PlayerXpEvent.PickupXp` | event | none | none | none | 0 | pickup_xp |
| `CalculatePlayerTurnEvent` | event | dispatch | dispatch | none | 1 | calculate_player_turn |
| `PlayerDestroyItemEvent` | event | dispatch | dispatch | none | 1 | player_destroy_item |
| `PlayerEvent.BreakSpeed` | event | dispatch | dispatch | none | 1 | player_break_speed |
| `PlayerEvent.HarvestCheck` | event | dispatch | dispatch | none | 1 | player_harvest_check |
| `PlayerEvent.PlayerLoggedInEvent` | event | dispatch | dispatch | none | 14 | player_logged_in |
| `PlayerEvent.TabListNameFormat` | event | dispatch | none | dispatch | 1 | player_tab_list_name_format |
| `PlayerXpEvent.XpChange` | event | dispatch | dispatch | none | 1 | player_xp_change |
| `AdvancementEvent.AdvancementProgressEvent` | event | behaviour | behaviour | behaviour | 14 | player_advancement_progress |
| `CanContinueSleepingEvent` | event | behaviour | behaviour | behaviour | 4 | can_continue_sleeping |
| `ExplosionEvent.Detonate` | event | behaviour | behaviour | none | 19 | explosion_detonate |
| `ExplosionEvent.Start` | event | behaviour | behaviour | none | 12 | explosion_start |
| `ExplosionKnockbackEvent` | event | behaviour | behaviour | none | 12 | explosion_knockback |
| `Fake players` | system | behaviour | behaviour | behaviour | 18 | fake_player|fake_action |
| `IPlayerExtension.isCloseEnough(Entity, double)` | extension | behaviour | behaviour | behaviour | 671 | player_within_entity_reach,player,entity |
| `IPlayerExtension.isFakePlayer()` | extension | behaviour | behaviour | behaviour | 178 | player_is_fake,player |
| `IPlayerExtension.mayFly()` | extension | behaviour | behaviour | behaviour | 177 | player_may_fly,player |
| `IPlayerExtension.openMenu(MenuProvider, BlockPos)` | extension | behaviour | behaviour | behaviour | 70 | player_open_mod_menu,players,player_open_menu |
| `IPlayerExtension.openMenu(MenuProvider, Consumer<RegistryFriendlyByteBuf>)` | extension | behaviour | behaviour | none | 2 | player_open_mod_menu,menu_extra_data |
| `ItemExpireEvent` | event | behaviour | behaviour | none | 6 | item_expire |
| `LivingDeathEvent` | event | behaviour | behaviour | behaviour | 55 | player_died,mob_killed,mob_died,living_death |
| `LivingExperienceDropEvent` | event | behaviour | behaviour | behaviour | 4 | living_experience_drop |
| `LivingSwapItemsEvent.Hands` | event | behaviour | behaviour | behaviour | 2 | player_swap_hands |
| `PlayerEvent.Clone` | event | behaviour | behaviour | none | 1 | player_clone |
| `PlayerEvent.NameFormat` | event | behaviour | behaviour | behaviour | 5 | player_name_format |
| `PlayerEvent.PlayerChangeGameModeEvent` | event | behaviour | behaviour | behaviour | 4 | player_game_mode_changed |
| `PlayerEvent.PlayerLoggedOutEvent` | event | behaviour | behaviour | behaviour | 5 | player_logged_out |
| `PlayerEvent.PlayerRespawnEvent` | event | behaviour | behaviour | none | 1 | player_respawned |
| `PlayerEvent.SaveToFile` | event | behaviour | none | behaviour | 1 | player_save_to_file |
| `PlayerHeartTypeEvent` | event | behaviour | behaviour | none | 1 | player_heart_type |
| `PlayerSetSpawnEvent` | event | behaviour | behaviour | none | 1 | player_set_spawn |
| `PlayerTickEvent.Post` | event | behaviour | behaviour | behaviour | 4 | player_tick_post |
| `PlayerTickEvent.Pre` | event | behaviour | behaviour | behaviour | 4 | player_tick_pre |
| `PlayerWakeUpEvent` | event | behaviour | behaviour | behaviour | 5 | player_bed_leave |
| `SleepFinishedTimeEvent` | event | behaviour | behaviour | none | 1 | sleep_finished_time |
| `StatAwardEvent` | event | behaviour | behaviour | none | 11 | player_stat_award |
| `XpOrbTargetingEvent` | event | behaviour | none | behaviour | 1 | xp_orb_targeting |

### living

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `BlockGrowFeatureEvent` | event | none | none | none | 0 | block_grow_feature |
| `BuildCreativeModeTabContentsEvent` | event | none | none | none | 0 | build_creative_mode_tab_contents |
| `GetEquipmentDropChanceEvent` | event | none | none | none | 0 | get_equipment_drop_chance |
| `IAttributeExtension.getBaseId()` | extension | none | none | none | 0 | - |
| `ILivingEntityExtension.sinkInFluid(type)` | extension | none | none | none | 0 | entity_fluid_vertical |
| `LevelEvent.CreateSpawnPosition` | event | none | none | none | 0 | create_spawn_position |
| `LivingGetProjectileEvent` | event | none | none | none | 0 | living_get_projectile |
| `LivingUseTotemEvent` | event | none | none | none | 0 | living_use_totem |
| `MobEffectEvent.Remove` | event | none | none | none | 0 | mob_effect_remove |
| `MobSpawnEvent.PositionCheck` | event | none | none | none | 0 | mob_spawn_position_check |
| `MobSpawnEvent.SpawnPlacementCheck` | event | none | none | none | 0 | mob_spawn_placement_check |
| `MobSplitEvent` | event | none | none | none | 0 | mob_split |
| `SpawnClusterSizeEvent` | event | none | none | none | 0 | mob_spawn_cluster_size |
| `TradeWithVillagerEvent` | event | none | none | none | 0 | trade_with_villager |
| `AnimalTameEvent` | event | dispatch | dispatch | none | 1 | animal_tame |
| `ILivingEntityExtension.canDrownInFluidType(type)` | extension | dispatch | dispatch | dispatch | 2 | entity_can_drown_in_fluid,living_drown |
| `ILivingEntityExtension.canSwimInFluidType(type)` | extension | dispatch | dispatch | none | 2 | entity_can_swim_in_fluid,can_swim_in_fluid |
| `ILivingEntityExtension.jumpInFluid(type)` | extension | dispatch | dispatch | none | 2 | entity_fluid_vertical,living_fluid_vertical |
| `ILivingEntityExtension.moveInFluid(type, movement, fallDistance)` | extension | dispatch | dispatch | none | 1 | entity_fluid_travel,living_fluid_travel |
| `IMobEffectExtension.getSortOrder(MobEffectInstance)` | extension | dispatch | dispatch | none | 2 | effect_sort_order |
| `LivingBreatheEvent` | event | dispatch | dispatch | dispatch | 3 | living_breathe |
| `LivingDestroyBlockEvent` | event | dispatch | dispatch | none | 2 | living_destroy_block |
| `LivingDrownEvent` | event | dispatch | none | dispatch | 1 | living_drown |
| `LivingEvent.LivingJumpEvent` | event | dispatch | dispatch | dispatch | 2 | living_jump |
| `LivingFallEvent` | event | dispatch | dispatch | dispatch | 8 | living_fall,fall_on |
| `LivingHealEvent` | event | dispatch | dispatch | dispatch | 2 | living_heal |
| `MobEffectEvent.Added` | event | dispatch | dispatch | none | 1 | mob_effect_added,mob_effect_added_detail |
| `PotionBrewEvent.Post` | event | dispatch | dispatch | none | 1 | potion_brew_post |
| `PotionBrewEvent.Pre` | event | dispatch | dispatch | none | 1 | potion_brew_pre |
| `ArmorHurtEvent` | event | behaviour | behaviour | behaviour | 10 | armor_hurt |
| `Custom stats, game rules, creative tabs, sound events` | system | behaviour | behaviour | dispatch | 47 | custom_stat|game_rule|creative_tab|sound_event |
| `Entity attributes and spawn placements` | system | behaviour | behaviour | none | 1 | entity_attributes|spawn_placement |
| `EntityAttributeModificationEvent` | event | behaviour | behaviour | none | 4 | modify_entity_attributes |
| `EntityJoinLevelEvent` | event | behaviour | behaviour | behaviour | 41 | mob_spawned,entity_join_level |
| `EntityMobGriefingEvent` | event | behaviour | none | behaviour | 1 | entity_mob_griefing |
| `FinalizeSpawnEvent` | event | behaviour | behaviour | none | 21 | mob_spawned,finalize_spawn |
| `IAttributeExtension.getDebugInfo(AttributeModifier, TooltipFlag)` | extension | behaviour | behaviour | none | 1 | attribute_modifier_format |
| `IAttributeExtension.getMergedStyle(boolean)` | extension | behaviour | behaviour | none | 1 | attribute_modifier_format |
| `IAttributeExtension.toBaseComponent(double, double, boolean, TooltipFlag)` | extension | behaviour | behaviour | none | 1 | attribute_modifier_format |
| `IAttributeExtension.toComponent(AttributeModifier, TooltipFlag)` | extension | behaviour | behaviour | none | 1 | attribute_modifier_format |
| `IAttributeExtension.toValueComponent(AttributeModifier.Operation, double, TooltipFlag)` | extension | behaviour | behaviour | none | 1 | attribute_modifier_format |
| `ILivingEntityExtension.onDamageTaken(container)` | extension | behaviour | behaviour | none | 2 | on_damage_taken |
| `ItemAttributeModifierEvent` | event | behaviour | behaviour | none | 17 | item_attribute_modifier |
| `LivingChangeTargetEvent` | event | behaviour | behaviour | behaviour | 43 | living_change_target |
| `LivingConversionEvent.Post` | event | behaviour | behaviour | none | 3 | living_conversion_post |
| `LivingConversionEvent.Pre` | event | behaviour | behaviour | none | 2 | living_conversion_pre |
| `LivingDamageEvent.Post` | event | behaviour | behaviour | none | 22 | living_damage_post |
| `LivingDamageEvent.Pre` | event | behaviour | behaviour | none | 3 | living_damage_pre |
| `LivingEntityUseItemEvent` | event | behaviour | behaviour | behaviour | 42 | living_entity_use_item_finish,living_entity_use_item_start,living_enti |
| `LivingEntityUseItemEvent.Finish` | event | behaviour | behaviour | none | 1 | living_entity_use_item_finish |
| `LivingEntityUseItemEvent.Start` | event | behaviour | behaviour | behaviour | 8 | living_entity_use_item_start |
| `LivingEntityUseItemEvent.Stop` | event | behaviour | behaviour | behaviour | 17 | living_entity_use_item_stop,release_using |
| `LivingEntityUseItemEvent.Tick` | event | behaviour | behaviour | behaviour | 16 | living_entity_use_item_tick,on_use_tick |
| `LivingEquipmentChangeEvent` | event | behaviour | behaviour | behaviour | 25 | living_equipment_change |
| `LivingEvent.LivingVisibilityEvent` | event | behaviour | behaviour | none | 3 | living_visibility |
| `LivingIncomingDamageEvent` | event | behaviour | behaviour | behaviour | 45 | living_incoming_damage |
| `LivingKnockBackEvent` | event | behaviour | behaviour | behaviour | 3 | living_knockback |
| `LivingShieldBlockEvent` | event | behaviour | behaviour | none | 3 | living_shield_block |
| `MobDespawnEvent` | event | behaviour | behaviour | none | 8 | mob_despawn |
| `MobEffectEvent.Applicable` | event | behaviour | behaviour | none | 2 | mob_effect_applicable |
| `Recipes (custom types, serializers, ingredients)` | system | behaviour | behaviour | behaviour | 194 | recipe_serializer|crafting_recipe|recipe_kind|ingredient |
| `Villager trades, brewing, fuel` | system | behaviour | behaviour | behaviour | 79 | trade|brewing|fuel |

### entities

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ArrowLooseEvent` | event | none | none | none | 0 | arrow_loose |
| `EntityStruckByLightningEvent` | event | none | none | none | 0 | entity_struck_by_lightning |
| `EntityTravelToDimensionEvent` | event | none | none | none | 0 | entity_travel_to_dimension |
| `IEntityExtension.canFluidExtinguish(type)` | extension | none | none | none | 0 | - |
| `IEntityExtension.canHydrateInFluidType(type)` | extension | none | none | none | 0 | - |
| `IEntityExtension.canSwimInFluidType(type)` | extension | none | none | none | 0 | - |
| `IEntityExtension.captureDrops()` | extension | none | none | none | 0 | entity_capture_drops,entity_take_captured_drops |
| `IEntityExtension.captureDrops(collection)` | extension | none | none | none | 0 | entity_capture_drops,entity_take_captured_drops |
| `IEntityExtension.copyAttachmentsFrom(entity, wasDeath)` | extension | none | none | none | 0 | copy_attachments_from |
| `IEntityExtension.getFluidFallDistanceModifier(type)` | extension | none | none | none | 0 | - |
| `IEntityExtension.getPersistentData()` | extension | none | none | none | 0 | - |
| `IEntityExtension.getSoundFromFluidType(type, action)` | extension | none | none | none | 0 | - |
| `IEntityExtension.isPushedByFluid(type)` | extension | none | none | none | 0 | - |
| `IEntityExtension.sendPairingData(player, consumer)` | extension | none | none | none | 0 | send_pairing_data |
| `LevelEvent.PotentialSpawns` | event | none | none | none | 0 | potential_spawns |
| `ArrowNockEvent` | event | dispatch | dispatch | none | 1 | arrow_nock |
| `BlockEvent.PortalSpawnEvent` | event | dispatch | dispatch | none | 2 | portal_spawn |
| `EntityTeleportEvent.EnderEntity` | event | dispatch | none | dispatch | 1 | ender_entity_teleport |
| `IEntityExtension.canStartSwimming()` | extension | dispatch | dispatch | none | 2 | can_start_swimming,can_swim_in_fluid |
| `IEntityExtension.canTrample(level, state, pos, distance)` | extension | dispatch | dispatch | dispatch | 2 | entity_can_trample,farmland_trample |
| `IEntityExtension.getFluidMotionScale(type)` | extension | dispatch | dispatch | dispatch | 3 | fluid_motion_scale,fluid_flow |
| `AttackEntityEvent` | event | behaviour | behaviour | none | 3 | attack_entity,client_attack_target |
| `BabyEntitySpawnEvent` | event | behaviour | behaviour | none | 3 | baby_entity_spawn |
| `BlockEvent.EntityMultiPlaceEvent` | event | behaviour | behaviour | none | 7 | entity_place |
| `BlockEvent.EntityPlaceEvent` | event | behaviour | behaviour | none | 7 | entity_place |
| `EnchantedEntityLootEvent` | event | behaviour | behaviour | behaviour | 7 | enchanted_entity_loot |
| `EntityEvent.EnteringSection` | event | behaviour | behaviour | none | 13 | entity_entering_section |
| `EntityEvent.EntityConstructing` | event | behaviour | behaviour | behaviour | 20 | entity_constructing |
| `EntityEvent.Size` | event | behaviour | behaviour | none | 5 | entity_size |
| `EntityInvulnerabilityCheckEvent` | event | behaviour | behaviour | behaviour | 14 | entity_invulnerability_check |
| `EntityLeaveLevelEvent` | event | behaviour | behaviour | behaviour | 24 | entity_leave_level |
| `EntityMountEvent` | event | behaviour | behaviour | behaviour | 31 | entity_mount |
| `EntityTeleportEvent` | event | behaviour | behaviour | behaviour | 20 | ender_entity_teleport,ender_pearl_teleport,item_consumption_teleport,s |
| `EntityTeleportEvent.EnderPearl` | event | behaviour | behaviour | behaviour | 5 | ender_pearl_teleport |
| `EntityTeleportEvent.ItemConsumption` | event | behaviour | behaviour | behaviour | 4 | item_consumption_teleport |
| `EntityTickEvent.Post` | event | behaviour | behaviour | none | 4 | entity_tick_post |
| `EntityTickEvent.Pre` | event | behaviour | behaviour | dispatch | 16 | entity_tick_pre |
| `IAbstractBoatExtension.canBoatInFluid(FluidState)` | extension | behaviour | behaviour | none | 2 | can_boat_in_fluid |
| `IAbstractBoatExtension.canBoatInFluid(FluidType)` | extension | behaviour | behaviour | none | 2 | can_boat_in_fluid |
| `IEntityExtension.canBeRiddenUnderFluidType(type, rider)` | extension | behaviour | behaviour | behaviour | 5 | rider_under_fluid |
| `IEntityExtension.canRiderInteract()` | extension | behaviour | behaviour | behaviour | 5 | rider_can_interact |
| `IEntityExtension.getBlockBounciness(pos, state)` | extension | behaviour | behaviour | none | 3 | block_bounciness,bounce_restitution |
| `IEntityExtension.getClassification(includeVehicles)` | extension | behaviour | behaviour | none | 2 | classification,entity_classification |
| `IEntityExtension.getFirstEyeInFluidType()` | extension | behaviour | behaviour | none | 1 | entity_eye_fluid |
| `IEntityExtension.getFluidTypeHeight(type)` | extension | behaviour | behaviour | none | 1 | entity_fluid_heights |
| `IEntityExtension.getMaxHeightFluidType()` | extension | behaviour | behaviour | none | 1 | entity_fluid_heights |
| `IEntityExtension.getParts()` | extension | behaviour | behaviour | behaviour | 496 | entity_parts,entity |
| `IEntityExtension.isAddedToLevel()` | extension | behaviour | behaviour | behaviour | 64 | entity_added_to_level,entity_join_level,entity_leave_level |
| `IEntityExtension.isEyeInFluidType(type)` | extension | behaviour | behaviour | none | 1 | entity_eye_fluid |
| `IEntityExtension.isInFluidType()` | extension | behaviour | behaviour | none | 1 | entity_fluid_heights |
| `IEntityExtension.isInFluidType(predicate)` | extension | behaviour | behaviour | none | 1 | entity_fluid_heights |
| `IEntityExtension.isInFluidType(state)` | extension | behaviour | behaviour | none | 1 | entity_fluid_heights |
| `IEntityExtension.isInFluidType(type)` | extension | behaviour | behaviour | none | 1 | entity_fluid_heights |
| `IEntityExtension.isMultipartEntity()` | extension | behaviour | behaviour | behaviour | 496 | entity_is_multipart,entity |
| `IEntityExtension.onAddedToLevel()` | extension | behaviour | behaviour | none | 2 | added_to_level |
| `IEntityExtension.onRemovedFromLevel()` | extension | behaviour | behaviour | none | 1 | removed_from_level |
| `IEntityExtension.shouldRiderSit()` | extension | behaviour | behaviour | behaviour | 5 | rider_sits |
| `ModifyCustomSpawnersEvent` | event | behaviour | behaviour | none | 2 | modify_custom_spawners,custom_spawner_tick |
| `PlayLevelSoundEvent` | event | behaviour | behaviour | behaviour | 10 | play_level_sound_at_entity,play_level_sound_at_position |
| `PlayLevelSoundEvent.AtEntity` | event | behaviour | behaviour | behaviour | 5 | play_level_sound_at_entity |
| `PlayerInteractEvent.EntityInteract` | event | behaviour | behaviour | dispatch | 6 | entity_interact |
| `ProjectileImpactEvent` | event | behaviour | behaviour | none | 3 | projectile_impact |

### items

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `EnchantmentLevelSetEvent` | event | none | none | none | 0 | enchantment_level_set |
| `IDispensibleContainerItemExtension.emptyContents(entity, level, pos, hitResult, container)` | extension | none | none | none | 0 | empty_contents |
| `IItemExtension.applyEnchantments(stack, enchantments)` | extension | none | none | none | 0 | apply_enchantments |
| `IItemExtension.canContinueUsing(stack, otherStack)` | extension | none | none | none | 0 | can_continue_using |
| `IItemExtension.doesSneakBypassUse(stack, level, pos, player)` | extension | none | none | none | 0 | does_sneak_bypass_use |
| `IItemExtension.getDamage(stack)` | extension | none | none | none | 0 | - |
| `IItemExtension.getSweepHitBox(stack, player, target)` | extension | none | none | none | 0 | sweep_hit_box |
| `IItemExtension.isDamageable(stack)` | extension | none | none | none | 0 | - |
| `IItemExtension.isNotReplaceableByPickAction(stack, player, slot)` | extension | none | none | none | 0 | is_not_replaceable_by_pick_action |
| `IItemExtension.isPrimaryItemFor(stack, enchantment)` | extension | none | none | none | 0 | is_primary_item_for |
| `IItemExtension.onAnimalArmorTick(stack, level, mob)` | extension | none | none | none | 0 | animal_armor_tick |
| `IItemExtension.onDroppedByPlayer(stack, player)` | extension | none | none | none | 0 | on_dropped_by_player |
| `IItemExtension.onGlideDamage(stack, entity, slot)` | extension | none | none | none | 0 | glide_damage |
| `IItemExtension.onItemUseFirst(stack, context)` | extension | none | none | none | 0 | on_item_use_first |
| `IItemStackExtension.doesSneakBypassUse(LevelReader, BlockPos, Player)` | extension | none | none | none | 0 | does_sneak_bypass_use |
| `IItemStackExtension.getCapability(ItemCapability<T, Void>)` | extension | none | none | none | 0 | - |
| `IItemStackExtension.getSweepHitBox(Player, Entity)` | extension | none | none | none | 0 | sweep_hit_box |
| `IItemStackExtension.isNotReplaceableByPickAction(Player, int)` | extension | none | none | none | 0 | is_not_replaceable_by_pick_action |
| `IItemStackExtension.isPrimaryItemFor(Holder<Enchantment>)` | extension | none | none | none | 0 | is_primary_item_for |
| `IItemStackExtension.onAnimalArmorTick(Level, Mob)` | extension | none | none | none | 0 | animal_armor_tick |
| `IItemStackExtension.onDroppedByPlayer(Player)` | extension | none | none | none | 0 | on_dropped_by_player |
| `IItemStackExtension.onGlideDamage(LivingEntity, EquipmentSlot)` | extension | none | none | none | 0 | glide_damage |
| `IItemStackExtension.onItemUseFirst(UseOnContext)` | extension | none | none | none | 0 | on_item_use_first |
| `IItemStackExtension.onStopUsing(LivingEntity, int)` | extension | none | none | none | 0 | on_stop_using |
| `InputEvent.MouseButton.Post` | event | none | none | none | 0 | mouse_button_post |
| `InputEvent.MouseScrollingEvent` | event | none | none | none | 0 | mouse_scrolling |
| `AnvilCraftEvent.Post` | event | dispatch | dispatch | none | 1 | anvil_craft_post |
| `AnvilCraftEvent.Pre` | event | dispatch | dispatch | none | 1 | anvil_craft_pre |
| `GetEnchantmentLevelEvent` | event | dispatch | dispatch | none | 2 | get_enchantment_level,get_enchantment_level_for |
| `GrindstoneEvent.OnPlaceItem` | event | dispatch | dispatch | none | 2 | grindstone_place |
| `GrindstoneEvent.OnTakeItem` | event | dispatch | dispatch | none | 1 | grindstone_take |
| `IItemExtension.canBeHurtBy(stack, source)` | extension | dispatch | dispatch | none | 1 | can_be_hurt_by |
| `IItemExtension.getAllEnchantments(stack, lookup)` | extension | dispatch | dispatch | none | 2 | get_enchantment_level |
| `IItemExtension.getEnchantmentLevel(instance, enchantment)` | extension | dispatch | dispatch | none | 2 | get_enchantment_level,get_enchantment_level_for |
| `IItemExtension.getEquipSound(stack)` | extension | dispatch | dispatch | none | 1 | get_equip_sound |
| `IItemExtension.getXpRepairRatio(stack)` | extension | dispatch | dispatch | none | 1 | xp_repair_ratio |
| `IItemExtension.isCombineRepairable(stack)` | extension | dispatch | dispatch | none | 1 | is_combine_repairable |
| `IItemExtension.isPiglinCurrency(stack)` | extension | dispatch | dispatch | none | 1 | is_piglin_currency |
| `IItemExtension.makesPiglinsNeutral(stack, entity)` | extension | dispatch | dispatch | none | 1 | makes_piglins_neutral |
| `IItemExtension.onDestroyed(itemEntity, source)` | extension | dispatch | dispatch | none | 1 | item_destroyed |
| `IItemExtension.onEntityItemUpdate(stack, itemEntity)` | extension | dispatch | dispatch | none | 2 | on_entity_item_update |
| `IItemStackExtension.getAllEnchantments(HolderLookup.RegistryLookup<Enchantment>)` | extension | dispatch | dispatch | none | 2 | get_enchantment_level |
| `IItemStackExtension.getXpRepairRatio()` | extension | dispatch | dispatch | none | 1 | xp_repair_ratio |
| `IItemStackExtension.isCombineRepairable()` | extension | dispatch | dispatch | none | 1 | is_combine_repairable |
| `IItemStackExtension.isPiglinCurrency()` | extension | dispatch | dispatch | none | 1 | is_piglin_currency |
| `IItemStackExtension.makesPiglinsNeutral(LivingEntity)` | extension | dispatch | dispatch | none | 1 | makes_piglins_neutral |
| `IItemStackExtension.onDestroyed(ItemEntity, DamageSource)` | extension | dispatch | dispatch | none | 1 | item_destroyed |
| `IItemStackExtension.onEntityItemUpdate(ItemEntity)` | extension | dispatch | dispatch | none | 2 | on_entity_item_update |
| `ItemInstanceExtension.getEnchantmentLevel(Holder<Enchantment>)` | extension | dispatch | dispatch | none | 2 | get_enchantment_level,get_enchantment_level_for |
| `ItemStackedOnOtherEvent` | event | dispatch | none | dispatch | 2 | item_stacked_on_other |
| `PlayerEvent.ItemCraftedEvent` | event | dispatch | dispatch | none | 5 | item_crafted |
| `PlayerEvent.ItemSmeltedEvent` | event | dispatch | dispatch | none | 1 | item_smelted |
| `AnvilUpdateEvent` | event | behaviour | behaviour | none | 8 | anvil_update |
| `BlockEvent.BlockToolModificationEvent` | event | behaviour | behaviour | none | 28 | block_tool_modification |
| `EnchantedBlockLootEvent` | event | behaviour | behaviour | none | 1 | enchanted_block_loot |
| `IItemExtension.canEquip(stack, slot, entity)` | extension | behaviour | behaviour | dispatch | 35 | can_equip |
| `IItemExtension.canFitInsideContainerItems(stack)` | extension | behaviour | behaviour | none | 1 | can_fit_inside_container_items |
| `IItemExtension.canGrindstoneRepair(stack)` | extension | behaviour | behaviour | none | 2 | can_grindstone_repair |
| `IItemExtension.canPerformAction(instance, ability)` | extension | behaviour | behaviour | none | 31 | can_perform_action,block_tool_modification |
| `IItemExtension.canWalkOnPowderedSnow(stack, entity)` | extension | behaviour | behaviour | none | 1 | can_walk_on_powdered_snow |
| `IItemExtension.createEntity(level, entity, stack)` | extension | behaviour | behaviour | none | 1 | create_item_entity |
| `IItemExtension.damageItem(stack, amount, entity, onBreak)` | extension | behaviour | behaviour | none | 2 | damage_item |
| `IItemExtension.getCraftingRemainder(instance)` | extension | behaviour | behaviour | dispatch | 42 | crafting_remainder |
| `IItemExtension.getCreatorModId(registries, stack)` | extension | behaviour | behaviour | none | 1 | creator_mod_id |
| `IItemExtension.getDefaultAttributeModifiers(stack)` | extension | behaviour | behaviour | dispatch | 20 | default_attribute_modifiers,item_attribute_modifier |
| `IItemExtension.getEntityLifespan(stack, level)` | extension | behaviour | behaviour | none | 7 | item_lifespan,item_expire |
| `IItemExtension.getEquipmentSlot(stack)` | extension | behaviour | behaviour | none | 2 | equippable_slot,item_equippable_slot |
| `IItemExtension.getHighlightTip(stack, name)` | extension | behaviour | behaviour | none | 2 | highlight_tip |
| `IItemExtension.getMaxDamage(stack)` | extension | behaviour | behaviour | behaviour | 263 | stack_max_damage,max_damage,item |
| `IItemExtension.getMaxStackSize(stack)` | extension | behaviour | behaviour | behaviour | 286 | stack_max_stack_size,max_stack_size,item |
| `IItemExtension.hasCustomEntity(stack)` | extension | behaviour | behaviour | none | 1 | create_item_entity |
| `IItemExtension.isDamaged(stack)` | extension | behaviour | behaviour | none | 6 | damage_component |
| `IItemExtension.isGazeDisguise(stack, player, target)` | extension | behaviour | behaviour | none | 1 | is_gaze_disguise |
| `IItemExtension.onEntitySwing(stack, entity, hand)` | extension | behaviour | behaviour | none | 1 | on_entity_swing |
| `IItemExtension.onLeftClickEntity(stack, player, entity)` | extension | behaviour | behaviour | none | 1 | on_left_click_entity |
| `IItemExtension.onStopUsing(stack, entity, timeLeft)` | extension | behaviour | behaviour | behaviour | 9 | on_stop_using,release_using |
| `IItemExtension.setDamage(stack, damage)` | extension | behaviour | behaviour | dispatch | 22 | set_damage |
| `IItemExtension.shouldCauseBlockBreakReset(oldStack, newStack)` | extension | behaviour | behaviour | none | 2 | should_cause_block_break_reset |
| `IItemExtension.shouldCauseReequipAnimation(stack, oldStack, equipped)` | extension | behaviour | behaviour | none | 3 | should_cause_reequip_animation,should_cause_reequip_animation_in_slot |
| `IItemExtension.supportsEnchantment(stack, enchantment)` | extension | behaviour | behaviour | none | 2 | supports_enchantment,enchantment_supports |
| `IItemStackExtension.canEquip(EquipmentSlot, LivingEntity)` | extension | behaviour | behaviour | dispatch | 35 | can_equip |
| `IItemStackExtension.canFitInsideContainerItems()` | extension | behaviour | behaviour | none | 1 | can_fit_inside_container_items |
| `IItemStackExtension.canGrindstoneRepair()` | extension | behaviour | behaviour | none | 2 | can_grindstone_repair |
| `IItemStackExtension.canWalkOnPowderedSnow(LivingEntity)` | extension | behaviour | behaviour | none | 1 | can_walk_on_powdered_snow |
| `IItemStackExtension.getAttributeModifiers()` | extension | behaviour | behaviour | dispatch | 20 | default_attribute_modifiers,item_attribute_modifier |
| `IItemStackExtension.getCapability(ItemCapability<T, C>, C)` | extension | behaviour | behaviour | behaviour | 196 | item |
| `IItemStackExtension.getEntityLifespan(Level)` | extension | behaviour | behaviour | none | 1 | item_lifespan |
| `IItemStackExtension.getEquipmentSlot()` | extension | behaviour | behaviour | none | 1 | equippable_slot |
| `IItemStackExtension.getHighlightTip(Component)` | extension | behaviour | behaviour | none | 2 | highlight_tip |
| `IItemStackExtension.isGazeDisguise(Player, LivingEntity)` | extension | behaviour | behaviour | none | 1 | is_gaze_disguise |
| `IItemStackExtension.onEntitySwing(LivingEntity, InteractionHand)` | extension | behaviour | behaviour | none | 1 | on_entity_swing |
| `IItemStackExtension.shouldCauseBlockBreakReset(ItemStack)` | extension | behaviour | behaviour | none | 2 | should_cause_block_break_reset |
| `IItemStackExtension.supportsEnchantment(Holder<Enchantment>)` | extension | behaviour | behaviour | none | 1 | supports_enchantment |
| `InputEvent.MouseButton.Pre` | event | behaviour | behaviour | none | 2 | mouse_button_pre |
| `Item abilities` | system | behaviour | behaviour | none | 4 | item_abilit |
| `ItemEntityPickupEvent.Post` | event | behaviour | behaviour | dispatch | 3 | item_picked_up_post |
| `ItemEntityPickupEvent.Pre` | event | behaviour | behaviour | dispatch | 6 | item_picked_up |
| `ItemFishedEvent` | event | behaviour | behaviour | dispatch | 4 | item_fished |
| `ItemInstanceExtension.canPerformAction(ItemAbility)` | extension | behaviour | behaviour | none | 31 | can_perform_action,block_tool_modification |
| `ItemInstanceExtension.getCraftingRemainder()` | extension | behaviour | behaviour | dispatch | 42 | crafting_remainder |
| `ItemInstanceExtension.getTagEnchantments()` | extension | behaviour | behaviour | behaviour | 35 | enchantments |
| `ItemTossEvent` | event | behaviour | behaviour | behaviour | 39 | item_toss |
| `PlayerInteractEvent.RightClickItem` | event | behaviour | behaviour | behaviour | 39 | use_item,right_click_item |
| `RegisterCapabilitiesEvent` | event | behaviour | behaviour | none | 4 | block_capability,block_entity_capability |
| `RegisterItemDecorationsEvent` | event | behaviour | behaviour | none | 3 | item_decorations |
| `UseItemOnBlockEvent` | event | behaviour | behaviour | behaviour | 7 | use_on,use_item_on_block |

### blocks

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `Hidden neighbour faces (`hidesNeighborFace`)` | system | none | none | none | 0 | hides_neighbo|hidden_neighbo |
| `IBaseRailBlockExtension.canMakeSlopes(state, level, pos)` | extension | none | none | none | 0 | rail_can_make_slopes |
| `IBaseRailBlockExtension.getRailDirection(state, level, pos, cart)` | extension | none | none | none | 0 | rail_direction |
| `IBaseRailBlockExtension.isFlexibleRail(state, level, pos)` | extension | none | none | none | 0 | rail_flexible |
| `IBaseRailBlockExtension.isValidRailShape(shape)` | extension | none | none | none | 0 | rail_valid_shape |
| `IBlockExtension.canDropFromExplosion(state, level, pos, explosion)` | extension | none | none | none | 0 | can_drop_from_explosion |
| `IBlockExtension.canHarvestBlock(state, level, pos, player)` | extension | none | none | none | 0 | can_harvest_block |
| `IBlockExtension.canSustainPlant(state, level, pos, direction, plantState)` | extension | none | none | none | 0 | can_sustain_plant |
| `IBlockExtension.getBeaconColorMultiplier(state, level, pos, beaconPos)` | extension | none | none | none | 0 | beacon_color_multiplier |
| `IBlockExtension.getExpDrop(state, level, pos, blockEntity, breaker, tool)` | extension | none | none | none | 0 | exp_drop |
| `IBlockExtension.getRelocability(level, pos, state)` | extension | none | none | none | 0 | block_relocatable_in_level,block_relocatable |
| `IBlockExtension.getRespawnPosition(state, entityType, level, pos, angle)` | extension | none | none | none | 0 | respawn_position |
| `IBlockExtension.getStateAtViewpoint(state, level, pos, viewpoint)` | extension | none | none | none | 0 | state_at_viewpoint |
| `IBlockExtension.getToolModifiedState(state, context, ability, simulate)` | extension | none | none | none | 0 | tool_modified_state |
| `IBlockExtension.hasDynamicLightEmission(state)` | extension | none | none | none | 0 | - |
| `IBlockExtension.hidesNeighborFace(level, pos, state, neighborState, direction)` | extension | none | none | none | 0 | register_face_hiders,register_face_hiding |
| `IBlockExtension.isScaffolding(state, level, pos, entity)` | extension | none | none | none | 0 | is_scaffolding |
| `IBlockExtension.isSlimeBlock(state)` | extension | none | none | none | 0 | is_slime_block |
| `IBlockExtension.isStickyBlock(state)` | extension | none | none | none | 0 | is_sticky_block |
| `IBlockExtension.supportsExternalFaceHiding(state)` | extension | none | none | none | 0 | supports_external_face_hiding |
| `IBlockGetterExtension.getAuxLightManager(BlockPos)` | extension | none | none | none | 0 | block_aux_light |
| `IBlockGetterExtension.getAuxLightManager(ChunkPos)` | extension | none | none | none | 0 | block_aux_light |
| `IBlockStateExtension.canDropFromExplosion(state, level, pos, explosion)` | extension | none | none | none | 0 | can_drop_from_explosion |
| `IBlockStateExtension.canHarvestBlock(state, level, pos, player)` | extension | none | none | none | 0 | can_harvest_block |
| `IBlockStateExtension.canSustainPlant(state, level, pos, direction, plantState)` | extension | none | none | none | 0 | can_sustain_plant |
| `IBlockStateExtension.getBeaconColorMultiplier(state, level, pos, beaconPos)` | extension | none | none | none | 0 | beacon_color_multiplier |
| `IBlockStateExtension.getExpDrop(state, level, pos, blockEntity, breaker, tool)` | extension | none | none | none | 0 | exp_drop |
| `IBlockStateExtension.getRelocability(level, pos, state)` | extension | none | none | none | 0 | block_relocatable_in_level,block_relocatable |
| `IBlockStateExtension.getRespawnPosition(state, entityType, level, pos, angle)` | extension | none | none | none | 0 | respawn_position |
| `IBlockStateExtension.getStateAtViewpoint(state, level, pos, viewpoint)` | extension | none | none | none | 0 | state_at_viewpoint |
| `IBlockStateExtension.getToolModifiedState(state, context, ability, simulate)` | extension | none | none | none | 0 | tool_modified_state |
| `IBlockStateExtension.hasDynamicLightEmission(state)` | extension | none | none | none | 0 | - |
| `IBlockStateExtension.hidesNeighborFace(level, pos, state, neighborState, direction)` | extension | none | none | none | 0 | register_face_hiders,register_face_hiding |
| `IBlockStateExtension.isScaffolding(state, level, pos, entity)` | extension | none | none | none | 0 | is_scaffolding |
| `IBlockStateExtension.isSlimeBlock(state)` | extension | none | none | none | 0 | is_slime_block |
| `IBlockStateExtension.isStickyBlock(state)` | extension | none | none | none | 0 | is_sticky_block |
| `IBlockStateExtension.supportsExternalFaceHiding(state)` | extension | none | none | none | 0 | supports_external_face_hiding |
| `NoteBlockEvent.Change` | event | none | none | none | 0 | note_block_change |
| `PistonEvent.Post` | event | none | none | none | 0 | piston_post |
| `PlayerInteractEvent.LeftClickBlock` | event | none | none | none | 0 | left_click_block |
| `BlockEvent.FarmlandTrampleEvent` | event | dispatch | none | dispatch | 1 | farmland_trample |
| `IBlockExtension.canStickTo(state, otherState)` | extension | dispatch | dispatch | none | 1 | can_stick_to |
| `IBlockExtension.collisionExtendsVertically(state, level, pos, entity)` | extension | dispatch | dispatch | none | 1 | collision_extends_vertically |
| `IBlockExtension.getFriction(state, level, pos, entity)` | extension | dispatch | dispatch | dispatch | 4 | friction |
| `IBlockExtension.getLightEmission(state, level, pos)` | extension | dispatch | dispatch | dispatch | 10 | light_emission |
| `IBlockExtension.isLadder(state, level, pos, entity)` | extension | dispatch | dispatch | dispatch | 3 | is_ladder |
| `IBlockExtension.makesOpenTrapdoorAboveClimbable(state, level, pos, stateAbove)` | extension | dispatch | none | dispatch | 1 | makes_open_trapdoor_above_climbable |
| `IBlockExtension.onCaughtFire(state, level, pos, direction, igniter, stack)` | extension | dispatch | dispatch | none | 1 | on_caught_fire |
| `IBlockExtension.onTreeGrow(state, level, posConsumer, random, pos, feature)` | extension | dispatch | dispatch | none | 6 | on_tree_grow |
| `IBlockExtension.rotate(state, level, pos, rotation)` | extension | dispatch | dispatch | none | 2 | rotate |
| `IBlockExtension.shouldCheckWeakPower(state, level, pos, direction)` | extension | dispatch | dispatch | none | 1 | should_check_weak_power |
| `IBlockStateExtension.canStickTo(state, otherState)` | extension | dispatch | dispatch | none | 1 | can_stick_to |
| `IBlockStateExtension.collisionExtendsVertically(state, level, pos, entity)` | extension | dispatch | dispatch | none | 1 | collision_extends_vertically |
| `IBlockStateExtension.getFriction(state, level, pos, entity)` | extension | dispatch | dispatch | dispatch | 4 | friction |
| `IBlockStateExtension.getLightEmission(state, level, pos)` | extension | dispatch | dispatch | dispatch | 10 | light_emission |
| `IBlockStateExtension.isLadder(state, level, pos, entity)` | extension | dispatch | dispatch | dispatch | 3 | is_ladder |
| `IBlockStateExtension.onCaughtFire(state, level, pos, direction, igniter, stack)` | extension | dispatch | dispatch | none | 1 | on_caught_fire |
| `IBlockStateExtension.onTreeGrow(state, level, posConsumer, random, pos, feature)` | extension | dispatch | dispatch | none | 6 | on_tree_grow |
| `IBlockStateExtension.rotate(state, level, pos, rotation)` | extension | dispatch | dispatch | none | 2 | rotate |
| `IBlockStateExtension.shouldCheckWeakPower(state, level, pos, direction)` | extension | dispatch | dispatch | none | 1 | should_check_weak_power |
| `NoteBlockEvent.Play` | event | dispatch | dispatch | none | 1 | note_block_play |
| `PistonEvent.Pre` | event | dispatch | dispatch | none | 1 | piston_pre |
| `BlockEvent.NeighborNotifyEvent` | event | behaviour | behaviour | none | 1 | neighbor_notify |
| `BlockItemExtension.onBlockPlacedBy(context, level, pos, state, placer, stack)` | extension | behaviour | behaviour | none | 1 | on_block_placed_by |
| `BonemealEvent` | event | behaviour | behaviour | none | 2 | bonemeal |
| `BreakBlockEvent` | event | behaviour | behaviour | dispatch | 44 | break_block |
| `CropGrowEvent.Post` | event | behaviour | behaviour | none | 1 | crop_grow_post |
| `CropGrowEvent.Pre` | event | behaviour | behaviour | none | 1 | crop_grow_pre |
| `ExtractBlockOutlineRenderStateEvent` | event | behaviour | behaviour | none | 2 | block_highlight |
| `IBlockExtension.addLandingEffects(state, level, pos, stateBelow, entity, count)` | extension | behaviour | behaviour | none | 1 | add_landing_effects |
| `IBlockExtension.addRunningEffects(state, level, pos, entity)` | extension | behaviour | behaviour | none | 1 | add_running_effects |
| `IBlockExtension.canBeConnectedTo(state, direction, neighborBlock)` | extension | behaviour | behaviour | none | 1 | can_be_connected_to |
| `IBlockExtension.canBeHydrated(state, level, pos, fluid)` | extension | behaviour | behaviour | none | 1 | can_be_hydrated |
| `IBlockExtension.canEntityDestroy(state, level, pos, entity)` | extension | behaviour | behaviour | none | 3 | can_entity_destroy |
| `IBlockExtension.getAdjacentBlockPathType(state, level, pos, mob, pathType)` | extension | behaviour | behaviour | none | 1 | adjacent_block_path_type |
| `IBlockExtension.getAppearance(state, level, pos, direction, neighborState, neighborPos)` | extension | behaviour | behaviour | none | 2 | block_appearance,level_block_appearance |
| `IBlockExtension.getBlockPathType(state, level, pos, mob)` | extension | behaviour | behaviour | none | 2 | block_path_type |
| `IBlockExtension.getBounceRestitution(level, pos, state, entity)` | extension | behaviour | behaviour | none | 3 | bounce_restitution |
| `IBlockExtension.getBubbleColumnDirection(state)` | extension | behaviour | behaviour | none | 2 | bubble_column_direction |
| `IBlockExtension.getCloneItemStack(level, pos, state, includeData, player)` | extension | behaviour | none | behaviour | 1 | clone_item_stack |
| `IBlockExtension.getEnchantPowerBonus(state, level, pos)` | extension | behaviour | behaviour | none | 5 | enchant_power_bonus |
| `IBlockExtension.getExplosionResistance(state, level, pos, explosion)` | extension | behaviour | behaviour | dispatch | 10 | explosion_resistance |
| `IBlockExtension.getFireSpreadSpeed(state, level, pos, direction)` | extension | behaviour | behaviour | none | 9 | fire_odds |
| `IBlockExtension.getFlammability(state, level, pos, direction)` | extension | behaviour | behaviour | none | 9 | fire_odds |
| `IBlockExtension.getMapColor(state, level, pos, defaultColor)` | extension | behaviour | behaviour | none | 12 | map_color,map_color_at |
| `IBlockExtension.getModelData(state, level, pos)` | extension | behaviour | behaviour | none | 4 | block_state_model_data,block_model_data |
| `IBlockExtension.getPistonPushReaction(state)` | extension | behaviour | behaviour | dispatch | 2 | piston_push_reaction |
| `IBlockExtension.getSoundType(state, level, pos, entity)` | extension | behaviour | behaviour | dispatch | 3 | sound_type |
| `IBlockExtension.getWeakChanges(state, level, pos)` | extension | behaviour | behaviour | none | 2 | weak_changes |
| `IBlockExtension.ignitedByLava(state, level, pos, direction)` | extension | behaviour | behaviour | none | 1 | ignited_by_lava |
| `IBlockExtension.isBurning(state, level, pos)` | extension | behaviour | behaviour | none | 3 | is_burning |
| `IBlockExtension.isFertile(state, level, pos)` | extension | behaviour | behaviour | none | 1 | is_fertile |
| `IBlockExtension.isFireSource(state, level, pos, direction)` | extension | behaviour | behaviour | none | 1 | is_fire_source |
| `IBlockExtension.isFlammable(state, level, pos, direction)` | extension | behaviour | behaviour | none | 9 | fire_odds |
| `IBlockExtension.onBlockExploded(state, level, pos, explosion)` | extension | behaviour | behaviour | none | 1 | on_block_exploded |
| `IBlockExtension.onBlockStateChange(level, pos, oldState, newState)` | extension | behaviour | behaviour | none | 2 | on_block_state_change |
| `IBlockExtension.onDestroyedByPlayer(state, level, pos, player, stack, willHarvest, fluid)` | extension | behaviour | behaviour | none | 1 | on_destroyed_by_player |
| `IBlockExtension.onDestroyedByPushReaction(state, level, pos, direction, fluid)` | extension | behaviour | behaviour | none | 1 | on_destroyed_by_push_reaction |
| `IBlockExtension.onNeighborChange(state, level, pos, fromPos)` | extension | behaviour | behaviour | behaviour | 3 | on_neighbor_change |
| `IBlockExtension.playFallSound(state, level, pos, entity)` | extension | behaviour | behaviour | dispatch | 3 | sound_type |
| `IBlockExtension.playStepSound(state, level, pos, entity, volume, pitch)` | extension | behaviour | behaviour | dispatch | 3 | sound_type |
| `IBlockExtension.shouldDisplayFluidOverlay(state, level, pos, fluid)` | extension | behaviour | behaviour | dispatch | 4 | should_display_fluid_overlay_at,should_display_fluid_overlay |
| `IBlockExtension.shouldHideAdjacentFluidFace(state, direction, fluid)` | extension | behaviour | behaviour | dispatch | 4 | should_hide_adjacent_fluid_face_at,should_hide_adjacent_fluid_face |
| `IBlockGetterExtension.getModelData(BlockPos)` | extension | behaviour | behaviour | behaviour | 400 | model_data,block,block_tint |
| `IBlockStateExtension.addLandingEffects(state, level, pos, stateBelow, entity, count)` | extension | behaviour | behaviour | none | 1 | add_landing_effects |
| `IBlockStateExtension.addRunningEffects(state, level, pos, entity)` | extension | behaviour | behaviour | none | 1 | add_running_effects |
| `IBlockStateExtension.canBeConnectedTo(state, direction, neighborBlock)` | extension | behaviour | behaviour | none | 1 | can_be_connected_to |
| `IBlockStateExtension.canBeHydrated(state, level, pos, fluid)` | extension | behaviour | behaviour | none | 1 | can_be_hydrated |
| `IBlockStateExtension.canEntityDestroy(state, level, pos, entity)` | extension | behaviour | behaviour | none | 3 | can_entity_destroy |
| `IBlockStateExtension.getAdjacentBlockPathType(state, level, pos, mob, pathType)` | extension | behaviour | behaviour | none | 1 | adjacent_block_path_type |
| `IBlockStateExtension.getAppearance(state, level, pos, direction, neighborState, neighborPos)` | extension | behaviour | behaviour | none | 2 | block_appearance,level_block_appearance |
| `IBlockStateExtension.getBlockPathType(state, level, pos, mob)` | extension | behaviour | behaviour | none | 2 | block_path_type |
| `IBlockStateExtension.getBounceRestitution(level, pos, state, entity)` | extension | behaviour | behaviour | none | 3 | bounce_restitution |
| `IBlockStateExtension.getBubbleColumnDirection(state)` | extension | behaviour | behaviour | none | 2 | bubble_column_direction |
| `IBlockStateExtension.getCloneItemStack(level, pos, state, includeData, player)` | extension | behaviour | none | behaviour | 1 | clone_item_stack |
| `IBlockStateExtension.getEnchantPowerBonus(state, level, pos)` | extension | behaviour | behaviour | none | 5 | enchant_power_bonus |
| `IBlockStateExtension.getExplosionResistance(state, level, pos, explosion)` | extension | behaviour | behaviour | dispatch | 10 | explosion_resistance |
| `IBlockStateExtension.getFireSpreadSpeed(state, level, pos, direction)` | extension | behaviour | behaviour | none | 9 | fire_odds |
| `IBlockStateExtension.getFlammability(state, level, pos, direction)` | extension | behaviour | behaviour | none | 9 | fire_odds |
| `IBlockStateExtension.getModelData(state, level, pos)` | extension | behaviour | behaviour | none | 4 | block_state_model_data,block_model_data |
| `IBlockStateExtension.getSoundType(state, level, pos, entity)` | extension | behaviour | behaviour | dispatch | 3 | sound_type |
| `IBlockStateExtension.getWeakChanges(state, level, pos)` | extension | behaviour | behaviour | none | 2 | weak_changes |
| `IBlockStateExtension.ignitedByLava(state, level, pos, direction)` | extension | behaviour | behaviour | none | 1 | ignited_by_lava |
| `IBlockStateExtension.isBurning(state, level, pos)` | extension | behaviour | behaviour | none | 3 | is_burning |
| `IBlockStateExtension.isFertile(state, level, pos)` | extension | behaviour | behaviour | none | 1 | is_fertile |
| `IBlockStateExtension.isFireSource(state, level, pos, direction)` | extension | behaviour | behaviour | none | 1 | is_fire_source |
| `IBlockStateExtension.isFlammable(state, level, pos, direction)` | extension | behaviour | behaviour | none | 9 | fire_odds |
| `IBlockStateExtension.onBlockExploded(state, level, pos, explosion)` | extension | behaviour | behaviour | none | 1 | on_block_exploded |
| `IBlockStateExtension.onBlockStateChange(level, pos, oldState, newState)` | extension | behaviour | behaviour | none | 2 | on_block_state_change |
| `IBlockStateExtension.onDestroyedByPlayer(state, level, pos, player, stack, willHarvest, fluid)` | extension | behaviour | behaviour | none | 1 | on_destroyed_by_player |
| `IBlockStateExtension.onDestroyedByPushReaction(state, level, pos, direction, fluid)` | extension | behaviour | behaviour | none | 1 | on_destroyed_by_push_reaction |
| `IBlockStateExtension.onNeighborChange(state, level, pos, fromPos)` | extension | behaviour | behaviour | behaviour | 3 | on_neighbor_change |
| `IBlockStateExtension.playFallSound(state, level, pos, entity)` | extension | behaviour | behaviour | dispatch | 3 | sound_type |
| `IBlockStateExtension.playStepSound(state, level, pos, entity, volume, pitch)` | extension | behaviour | behaviour | dispatch | 3 | sound_type |
| `IBlockStateExtension.shouldDisplayFluidOverlay(state, level, pos, fluid)` | extension | behaviour | behaviour | dispatch | 4 | should_display_fluid_overlay_at,should_display_fluid_overlay |
| `IBlockStateExtension.shouldHideAdjacentFluidFace(state, direction, fluid)` | extension | behaviour | behaviour | dispatch | 4 | should_hide_adjacent_fluid_face_at,should_hide_adjacent_fluid_face |
| `IFallableExtension.IFallableExtension.fallingTick(level, currentPosition, entity)` | extension | behaviour | behaviour | none | 2 | falling_tick,client_falling_tick |
| `PlayerInteractEvent.RightClickBlock` | event | behaviour | behaviour | behaviour | 19 | right_click_block |

### data

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `DefaultDataComponentsBoundEvent` | event | none | none | none | 0 | - |
| `LootTableLoadEvent` | event | dispatch | dispatch | none | 8 | loot_table_load |
| `Recipe book categories` | system | dispatch | dispatch | none | 1 | recipe_book_categor |
| `RecipesReceivedEvent` | event | dispatch | dispatch | none | 3 | recipes_received |
| `Biome modifiers` | system | behaviour | behaviour | none | 34 | biome_modifier |
| `BlockDropsEvent` | event | behaviour | behaviour | dispatch | 38 | loot_drops,block_drops |
| `Chunk data load/save (`ChunkDataEvent`)` | system | behaviour | behaviour | none | 3 | chunk_data |
| `ChunkDataEvent.Load` | event | behaviour | behaviour | none | 1 | chunk_data_load |
| `ChunkDataEvent.Save` | event | behaviour | behaviour | none | 1 | chunk_data_save |
| `Data attachments` | system | behaviour | behaviour | behaviour | 164 | attachment |
| `Data maps` | system | behaviour | behaviour | dispatch | 30 | data_map |
| `DataMapsUpdatedEvent` | event | behaviour | behaviour | none | 1 | data_maps_updated |
| `Global loot modifiers` | system | behaviour | behaviour | dispatch | 4 | loot_modifier |
| `IDataComponentHolderExtension.addToTooltip(DataComponentType<T>, Item.TooltipContext, TooltipDisplay, Consumer<Component>, TooltipFlag)` | extension | behaviour | behaviour | none | 1 | component_tooltip,item_resource_component_tooltip |
| `IDataComponentHolderExtension.addToTooltip(Supplier<? extends DataComponentType<T>>, Item.TooltipContext, TooltipDisplay, Consumer<Component>, TooltipFlag)` | extension | behaviour | behaviour | none | 1 | component_tooltip,item_resource_component_tooltip |
| `Key mappings` | system | behaviour | behaviour | none | 6 | key_mapping |
| `LivingDropsEvent` | event | behaviour | behaviour | behaviour | 24 | loot_drops,living_drops |
| `Load conditions (`ICondition`)` | system | behaviour | behaviour | behaviour | 82 | load_condition|conditions?_ |
| `ModifyDefaultComponentsEvent` | event | behaviour | behaviour | none | 6 | modify_default_components |
| `Moving structures (contraptions)` | system | behaviour | behaviour | none | 2 | moving_structure|structure_assembl|contraption|disassemble |
| `RegisterDataMapTypesEvent` | event | behaviour | behaviour | none | 7 | data_map_types |
| `RegisterEvent` | event | behaviour | behaviour | behaviour | 685 | component_types,enchant_effect,loot_function,loot_condition,blocks,ite |
| `RegisterRecipePropertiesEvent` | event | behaviour | behaviour | none | 8 | recipe_property_sets |
| `Structure modifiers` | system | behaviour | behaviour | behaviour | 219 | structure_modifier|structure |
| `Tags` | system | behaviour | behaviour | behaviour | 253 | /tags?[/_]|_tags?_|tag_ |
| `Worldgen (dimensions, chunk generators, biome sources, density functions, structure types)` | system | behaviour | behaviour | behaviour | 205 | chunk_generator|biome_source|density_function|structure_type|dimension |

### world

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ChunkTicketLevelUpdatedEvent` | event | none | none | none | 0 | chunk_ticket_level_updated |
| `ChunkWatchEvent.UnWatch` | event | none | none | none | 0 | chunk_unwatch |
| `ILevelExtension.getCapability(BlockCapability<T, C>, BlockPos, BlockState, BlockEntity, C)` | extension | none | none | none | 0 | - |
| `ILevelExtension.getCapability(BlockCapability<T, C>, BlockPos, C)` | extension | none | none | none | 0 | - |
| `ILevelExtension.getCapability(BlockCapability<T, Void>, BlockPos)` | extension | none | none | none | 0 | - |
| `ILevelExtension.getCapability(BlockCapability<T, Void>, BlockPos, BlockState, BlockEntity)` | extension | none | none | none | 0 | - |
| `ILevelExtension.getDescription()` | extension | none | none | none | 0 | - |
| `ILevelExtension.getDescriptionKey()` | extension | none | none | none | 0 | - |
| `ILevelExtension.getSessionData()` | extension | none | none | none | 0 | - |
| `ILevelExtension.invalidateCapabilities(BlockPos)` | extension | none | none | none | 0 | - |
| `ILevelExtension.invalidateCapabilities(ChunkPos)` | extension | none | none | none | 0 | - |
| `ChunkEvent.Load` | event | dispatch | dispatch | none | 2 | chunk_load,client_chunk_load |
| `ChunkEvent.Unload` | event | dispatch | dispatch | none | 2 | chunk_unload,client_chunk_unload |
| `ChunkWatchEvent.Sent` | event | behaviour | behaviour | none | 5 | chunk_sent |
| `ChunkWatchEvent.Watch` | event | behaviour | behaviour | none | 4 | chunk_watch |
| `Forced chunks (ticket controllers)` | system | behaviour | behaviour | none | 11 | ticket_controller|forced_chunk |
| `ILevelExtension.getModelDataManager()` | extension | behaviour | behaviour | behaviour | 6 | level_model_data,request_model_data_update |
| `ILevelReaderExtension.holder(ResourceKey<T>)` | extension | behaviour | behaviour | behaviour | 5 | registry_entry |
| `ILevelReaderExtension.holderOrThrow(ResourceKey<T>)` | extension | behaviour | behaviour | behaviour | 5 | registry_entry |
| `ILevelReaderExtension.isAreaLoaded(BlockPos, int)` | extension | behaviour | behaviour | none | 1 | is_area_loaded |
| `LevelTickEvent.Post` | event | behaviour | behaviour | none | 4 | level_tick_post |
| `LevelTickEvent.Pre` | event | behaviour | behaviour | none | 6 | level_tick_pre |
| `PlayLevelSoundEvent.AtPosition` | event | behaviour | behaviour | behaviour | 5 | play_level_sound_at_position |
| `ServerStartedEvent` | event | behaviour | behaviour | dispatch | 4 | world_lifecycle,server_started |
| `ServerStartingEvent` | event | behaviour | behaviour | none | 4 | world_lifecycle,server_starting |
| `ServerStoppedEvent` | event | behaviour | behaviour | dispatch | 8 | world_lifecycle,server_stopped |
| `ServerStoppingEvent` | event | behaviour | behaviour | none | 3 | world_lifecycle,server_stopping |

### other

| Unit | Kind | Now | native | wasm | tests | Route |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `AddSectionGeometryEvent` | event | none | none | none | 0 | add_section_geometry |
| `ComputeFovModifierEvent` | event | none | none | none | 0 | compute_fov_modifier |
| `CriticalHitEvent` | event | none | none | none | 0 | critical_hit |
| `DifficultyChangeEvent` | event | none | none | none | 0 | difficulty_changed |
| `PlayerInteractEvent.LeftClickEmpty` | event | none | none | none | 0 | left_click_empty |
| `PlayerInteractEvent.RightClickEmpty` | event | none | none | none | 0 | right_click_empty |
| `ViewportEvent.ComputeFov` | event | none | none | none | 0 | compute_fov |
| `AlterGroundEvent` | event | dispatch | none | dispatch | 1 | alter_ground |
| `CustomClickActionEvent` | event | dispatch | dispatch | none | 2 | custom_click_action |
| `EndermanAngerEvent` | event | dispatch | dispatch | none | 1 | enderman_anger |
| `FlipFrameEvent` | event | dispatch | dispatch | none | 1 | flip_frame |
| `RegisterDebugEntriesEvent` | event | dispatch | dispatch | none | 2 | debug_entry_lines,register_debug_entries |
| `VillageSiegeEvent` | event | dispatch | dispatch | none | 1 | village_siege |
| `CustomizeGuiOverlayEvent.BossEventProgress` | event | behaviour | behaviour | none | 1 | customize_boss_event_progress |
| `ExtendPoiTypesEvent` | event | behaviour | behaviour | dispatch | 3 | extend_poi_types |
| `Game tests` | system | behaviour | behaviour | none | 24 | game_test|register_game_tests |
| `GameRuleChangedEvent` | event | behaviour | behaviour | dispatch | 15 | game_rule_changed |
| `GameShuttingDownEvent` | event | behaviour | behaviour | none | 1 | game_shutting_down |
| `InputEvent.Key` | event | behaviour | behaviour | none | 8 | input_key,key_mapping_pre |
| `Mod loading (FML, `neoforge.mods.toml`, dependencies)` | system | behaviour | behaviour | behaviour | 113 | mod_manifest|manifest|dependency_order|mod_deps|load_order|mod_package |
| `ModelEvent.ModifyBakingResult` | event | behaviour | behaviour | none | 1 | modify_baking_result |
| `MovementInputUpdateEvent` | event | behaviour | behaviour | none | 4 | movement_input |
| `PlaySoundEvent` | event | behaviour | behaviour | behaviour | 10 | play_sound |
| `PlaySoundSourceEvent` | event | behaviour | behaviour | none | 3 | play_sound_source |
| `PlayStreamingSourceEvent` | event | behaviour | behaviour | none | 3 | play_streaming_source |
| `RegisterGameRuleCategoryEvent` | event | behaviour | behaviour | none | 4 | game_rule_category |
| `SelectMusicEvent` | event | behaviour | behaviour | none | 14 | music |
| `ServerAboutToStartEvent` | event | behaviour | behaviour | none | 4 | server_about_to_start |
| `ServerChatEvent` | event | behaviour | none | behaviour | 2 | server_chat |
| `SoundEngineLoadEvent` | event | behaviour | behaviour | none | 3 | sound_engine_load |
| `SubmitCustomGeometryEvent` | event | behaviour | behaviour | none | 10 | submit_custom_geometry |
| `SweepAttackEvent` | event | behaviour | behaviour | none | 5 | sweep_attack |
| `ToastAddEvent` | event | behaviour | behaviour | none | 2 | toast_add |
| `VanillaGameEvent` | event | behaviour | behaviour | behaviour | 13 | vanilla_game_event |
| `WindowResizeEvent` | event | behaviour | behaviour | none | 2 | window_resize |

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
| Load conditions (`ICondition`) | ✅ | behaviour | 82 |
| Networking (`RegisterPayloadHandlersEvent`) | ✅ | behaviour | 199 |
| Configuration tasks | ✅ native and wasm | dispatch | 3 |
| Permissions (`PermissionAPI`) | ✅ native and wasm | behaviour | 32 |
| Commands (`RegisterCommandsEvent`, client commands, argument types) | ✅ | behaviour | 4 |
| Game tests | ✅ | behaviour | 24 |
| Fake players | ✅ | behaviour | 18 |
| Capabilities (item / fluid / energy on blocks, entities, items) | ✅ | behaviour | 67 |
| Data attachments | ✅ | behaviour | 164 |
| Data maps | ✅ | behaviour | 30 |
| Tags | ✅ | behaviour | 253 |
| Recipes (custom types, serializers, ingredients) | ✅ | behaviour | 194 |
| Recipe book categories | ✅ | dispatch | 1 |
| Global loot modifiers | 🟡 data route runs at the `loot_drops` step (block, mob and use drops) and on container first rolls, fishing, brushing and `/loot`; conditions see the table, block, tool, explosion, `this` entity, origin place and `killed_by_player`; vault, trial spawner, armor stand and gift rolls, and `attacker` predicates are not covered | behaviour | 4 |
| Biome modifiers | ✅ | behaviour | 34 |
| Structure modifiers | 🟡 | behaviour | 219 |
| Worldgen (dimensions, chunk generators, biome sources, density functions, struct | ✅ | behaviour | 205 |
| Entity attributes and spawn placements | ✅ | behaviour | 1 |
| Forced chunks (ticket controllers) | ✅ | behaviour | 11 |
| Item abilities | ✅ | behaviour | 4 |
| Villager trades, brewing, fuel | ✅ | behaviour | 79 |
| Custom stats, game rules, creative tabs, sound events | ✅ | behaviour | 47 |
| Fluid types (`FluidType`) | ✅ | behaviour | 211 |
| Chunk data load/save (`ChunkDataEvent`) | ✅ | behaviour | 3 |
| GUI layers | ✅ | behaviour | 4 |
| Key mappings | ✅ | behaviour | 6 |
| Entity renderers and layers | ✅ | behaviour | 52 |
| Block entity renderers | ✅ | behaviour | 70 |
| Models (loaders, standalone, baking result) | 🟡 | behaviour | 18 |
| `ModelData` (dynamic block models) | ❌ blocked on design (needs public 26.3 docs) | behaviour | 19 |
| Render pipelines and shaders | ✅ | behaviour | 4 |
| Particles (providers, groups) | ✅ | behaviour | 2 |
| Item decorations and tooltips | ✅ | behaviour | 115 |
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

475 of 917 hooks have no behaviour evidence (310 none, 165 dispatch-only). Ranked by strength, then by the number of NeoForge events/rows that name the hook. Top 150 here; every hook is in the TSV (`kind=hook`).

| # | Hook | Now | Area | NeoForge rows naming it | Side |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | `get_enchantment_level_for` | none | items | 3 | both |
| 2 | `animal_armor_tick` | none | living | 2 | server |
| 3 | `beacon_color_multiplier` | none | client rendering | 2 | both |
| 4 | `block_aux_light` | none | block entities | 2 | client |
| 5 | `block_relocatable` | none | blocks | 2 | server |
| 6 | `block_relocatable_in_level` | none | blocks | 2 | server |
| 7 | `can_drop_from_explosion` | none | players | 2 | server |
| 8 | `can_harvest_block` | none | blocks | 2 | both |
| 9 | `can_sustain_plant` | none | other | 2 | server |
| 10 | `compute_fog_color` | none | client rendering | 2 | client |
| 11 | `does_sneak_bypass_use` | none | other | 2 | both |
| 12 | `entity_fluid_vertical` | none | fluids | 2 | both |
| 13 | `exp_drop` | none | players | 2 | server |
| 14 | `glide_damage` | none | living | 2 | server |
| 15 | `is_not_replaceable_by_pick_action` | none | other | 2 | server |
| 16 | `is_primary_item_for` | none | items | 2 | server |
| 17 | `is_scaffolding` | none | other | 2 | both |
| 18 | `is_slime_block` | none | blocks | 2 | server |
| 19 | `is_sticky_block` | none | blocks | 2 | server |
| 20 | `menu_closed` | none | menus | 2 | server |
| 21 | `menu_extra_data` | none | menus | 2 | server |
| 22 | `on_dropped_by_player` | none | players | 2 | server |
| 23 | `on_item_use_first` | none | items | 2 | server |
| 24 | `on_stop_using` | none | other | 2 | both |
| 25 | `register_face_hiders` | none | registries | 2 | client |
| 26 | `register_face_hiding` | none | registries | 2 | client |
| 27 | `render_name_tag` | none | client rendering | 2 | client |
| 28 | `respawn_position` | none | players | 2 | server |
| 29 | `spread_players_teleport` | none | players | 2 | server |
| 30 | `state_at_viewpoint` | none | blocks | 2 | client |
| 31 | `sweep_hit_box` | none | other | 2 | both |
| 32 | `tool_modified_state` | none | items | 2 | both |
| 33 | `add_section_geometry` | none | other | 1 | client |
| 34 | `apply_enchantments` | none | items | 1 | server |
| 35 | `arrow_loose` | none | entities | 1 | server |
| 36 | `block_bounciness` | none | blocks | 1 | both |
| 37 | `block_entity_render_bounding_box` | none | block entities | 1 | client |
| 38 | `block_grow_feature` | none | living | 1 | server |
| 39 | `build_creative_mode_tab_contents` | none | living | 1 | client |
| 40 | `camera_shake` | none | client rendering | 1 | client |
| 41 | `can_continue_using` | none | other | 1 | both |
| 42 | `can_player_sleep` | none | players | 1 | server |
| 43 | `can_start_swimming` | none | living | 1 | server |
| 44 | `chunk_ticket_level_updated` | none | world | 1 | server |
| 45 | `chunk_unwatch` | none | world | 1 | server |
| 46 | `client_chat` | none | client rendering | 1 | client |
| 47 | `client_chunk_load` | none | client rendering | 1 | client |
| 48 | `client_disconnecting` | none | client rendering | 1 | client |
| 49 | `client_level_load` | none | lifecycle | 1 | client |
| 50 | `client_level_unload` | none | lifecycle | 1 | client |
| 51 | `client_pause_change_post` | none | client rendering | 1 | client |
| 52 | `client_pause_change_pre` | none | client rendering | 1 | client |
| 53 | `client_player_change_game_type` | none | client rendering | 1 | client |
| 54 | `client_player_clone` | none | client rendering | 1 | client |
| 55 | `client_player_logging_in` | none | client rendering | 1 | client |
| 56 | `client_player_logging_out` | none | client rendering | 1 | client |
| 57 | `compute_fov` | none | other | 1 | client |
| 58 | `compute_fov_modifier` | none | other | 1 | client |
| 59 | `configure_main_render_target` | none | client rendering | 1 | client |
| 60 | `copy_attachments_from` | none | data | 1 | server |
| 61 | `create_skull_models` | none | client rendering | 1 | client |
| 62 | `create_spawn_position` | none | living | 1 | server |
| 63 | `critical_hit` | none | other | 1 | server |
| 64 | `debug_entry_lines` | none | other | 1 | client |
| 65 | `difficulty_changed` | none | other | 1 | server |
| 66 | `empty_contents` | none | other | 1 | server |
| 67 | `enchant_effect` | none | living | 1 | server |
| 68 | `enchantment_level_set` | none | items | 1 | server |
| 69 | `entity_can_swim_in_fluid` | none | fluids | 1 | both |
| 70 | `entity_fluid_travel` | none | fluids | 1 | both |
| 71 | `entity_struck_by_lightning` | none | entities | 1 | server |
| 72 | `entity_travel_to_dimension` | none | entities | 1 | server |
| 73 | `fluid_motion_scale` | none | fluids | 1 | server |
| 74 | `fluid_place_block` | none | fluids | 1 | server |
| 75 | `get_equipment_drop_chance` | none | living | 1 | server |
| 76 | `left_click_block` | none | blocks | 1 | server |
| 77 | `left_click_empty` | none | other | 1 | client |
| 78 | `level_save` | none | lifecycle | 1 | server |
| 79 | `living_get_projectile` | none | living | 1 | both |
| 80 | `living_use_totem` | none | living | 1 | server |
| 81 | `map_color_at` | none | client rendering | 1 | server |
| 82 | `menu_screen` | none | menus | 1 | client |
| 83 | `mob_effect_added` | none | living | 1 | server |
| 84 | `mob_effect_expired` | none | players | 1 | server |
| 85 | `mob_effect_remove` | none | living | 1 | server |
| 86 | `mob_spawn_cluster_size` | none | living | 1 | server |
| 87 | `mob_spawn_placement_check` | none | living | 1 | server |
| 88 | `mob_spawn_position_check` | none | living | 1 | server |
| 89 | `mob_split` | none | living | 1 | server |
| 90 | `mouse_button_post` | none | items | 1 | client |
| 91 | `mouse_scrolling` | none | items | 1 | client |
| 92 | `note_block_change` | none | blocks | 1 | server |
| 93 | `permissions_changed` | none | commands | 1 | server |
| 94 | `pickup_xp` | none | players | 1 | server |
| 95 | `piston_post` | none | blocks | 1 | server |
| 96 | `player_advancement_done` | none | players | 1 | server |
| 97 | `player_brewed_potion` | none | players | 1 | server |
| 98 | `player_changed_dimension` | none | players | 1 | server |
| 99 | `player_died` | none | players | 1 | server |
| 100 | `player_enchant_item` | none | players | 1 | server |
| 101 | `player_flyable_fall` | none | players | 1 | server |
| 102 | `player_item_smithed` | none | players | 1 | server |
| 103 | `player_load_from_file` | none | players | 1 | server |
| 104 | `player_respawn_position` | none | players | 1 | server |
| 105 | `player_spawn_phantoms` | none | players | 1 | server |
| 106 | `player_start_tracking` | none | players | 1 | server |
| 107 | `player_stop_tracking` | none | players | 1 | server |
| 108 | `player_switch_hotbar_slot_post` | none | menus | 1 | server |
| 109 | `player_switch_hotbar_slot_pre` | none | menus | 1 | server |
| 110 | `player_xp_level_change` | none | players | 1 | server |
| 111 | `potential_spawns` | none | entities | 1 | server |
| 112 | `rail_can_make_slopes` | none | blocks | 1 | server |
| 113 | `rail_direction` | none | blocks | 1 | both |
| 114 | `rail_flexible` | none | blocks | 1 | server |
| 115 | `rail_valid_shape` | none | blocks | 1 | server |
| 116 | `register_client_commands` | none | commands | 1 | client |
| 117 | `register_color_resolvers` | none | registries | 1 | client |
| 118 | `register_particle_groups` | none | registries | 1 | client |
| 119 | `register_particle_providers` | none | registries | 1 | client |
| 120 | `render_arm` | none | client rendering | 1 | client |
| 121 | `render_gui_post` | none | client rendering | 1 | client |
| 122 | `render_item_in_frame` | none | client rendering | 1 | client |
| 123 | `right_click_empty` | none | other | 1 | client |
| 124 | `screen_char_typed_post` | none | client rendering | 1 | client |
| 125 | `screen_key_pressed_post` | none | client rendering | 1 | client |
| 126 | `screen_key_released_post` | none | client rendering | 1 | client |
| 127 | `screen_key_released_pre` | none | client rendering | 1 | client |
| 128 | `screen_mouse_button_pressed_post` | none | client rendering | 1 | client |
| 129 | `screen_mouse_button_pressed_pre` | none | client rendering | 1 | client |
| 130 | `screen_mouse_button_released_post` | none | client rendering | 1 | client |
| 131 | `screen_mouse_button_released_pre` | none | client rendering | 1 | client |
| 132 | `screen_mouse_dragged_post` | none | client rendering | 1 | client |
| 133 | `screen_mouse_dragged_pre` | none | client rendering | 1 | client |
| 134 | `screen_mouse_scrolled_post` | none | client rendering | 1 | client |
| 135 | `screen_mouse_scrolled_pre` | none | client rendering | 1 | client |
| 136 | `screen_preedit_post` | none | client rendering | 1 | client |
| 137 | `screen_preedit_pre` | none | client rendering | 1 | client |
| 138 | `screenshot` | none | client rendering | 1 | client |
| 139 | `send_pairing_data` | none | other | 1 | server |
| 140 | `trade_with_villager` | none | living | 1 | server |
| 141 | `anvil_damaged` | none | living | 0 | server |
| 142 | `armor_stand_manipulate` | none | living | 0 | server |
| 143 | `beacon_state_change` | none | blocks | 0 | server |
| 144 | `block_break_progress_update` | none | blocks | 0 | server |
| 145 | `block_cook` | none | blocks | 0 | server |
| 146 | `block_damage_abort` | none | living | 0 | server |
| 147 | `block_dispense_armor` | none | living | 0 | server |
| 148 | `block_entity_view_distance` | none | block entities | 0 | client |
| 149 | `block_fade` | none | blocks | 0 | server |
| 150 | `block_failed_dispense` | none | blocks | 0 | server |

Weak hooks by area: commands 2 none + 1 dispatch, menus 18 none + 3 dispatch, block entities 6 none + 5 dispatch, fluids 10 none + 6 dispatch, networking 1 none + 2 dispatch, registries 6 none + 17 dispatch, lifecycle 3 none + 3 dispatch, client rendering 38 none + 19 dispatch, players 69 none + 13 dispatch, living 35 none + 20 dispatch, entities 20 none + 6 dispatch, items 18 none + 17 dispatch, blocks 32 none + 17 dispatch, data 3 none + 6 dispatch, world 4 none + 3 dispatch, other 45 none + 27 dispatch.

## Work packages

Split of the untested and weak routes (hooks, host and Registrar methods that NeoForge rows name, plus labelled hooks no row names) by area. Each lists its units with the NeoForge semantic and a test shape.

| Package | Test module to add | Weak units | Listed | Backlog |
| --- | ---: | ---: | ---: | ---: |
| [blocks](design/mod-api/test-packages/blocks.md) | `crates/horizon-client/src/game/blocks/neoforge_coverage_blocks_tests.rs` | 51 | 51 | 0 |
| [items](design/mod-api/test-packages/items.md) | `crates/horizon-client/src/game/items/neoforge_coverage_items_tests.rs` | 39 | 39 | 0 |
| [entities](design/mod-api/test-packages/entities.md) | `crates/horizon-client/src/game/entities/neoforge_coverage_entities_tests.rs` | 94 | 80 | 14 |
| [players-and-menus](design/mod-api/test-packages/players-and-menus.md) | `crates/horizon-client/src/game/interface/neoforge_coverage_players_tests.rs` | 108 | 80 | 28 |
| [world-and-fluids](design/mod-api/test-packages/world-and-fluids.md) | `crates/horizon-client/src/game/world/neoforge_coverage_world_tests.rs` | 57 | 57 | 0 |
| [client-rendering](design/mod-api/test-packages/client-rendering.md) | `crates/horizon-client/src/game/interface/neoforge_coverage_client_tests.rs` | 68 | 68 | 0 |
| [networking-and-registries](design/mod-api/test-packages/networking-and-registries.md) | `crates/horizon-client/src/game/network/neoforge_coverage_network_tests.rs` | 50 | 50 | 0 |
| [data-and-other](design/mod-api/test-packages/data-and-other.md) | `crates/horizon-client/src/game/modding/neoforge_coverage_data_tests.rs` | 90 | 80 | 10 |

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

### Hooks whose doc claims behaviour no test checks (350)

Hooks without behaviour evidence whose doc comment is longer than 160 characters (it describes engine behaviour: what is read where, what is dropped, what cancel does), longest doc first; top 60 shown with the first claim sentence.

| Hook | Now | Doc length | First claim |
| --- | ---: | ---: | ---: |
| `mob_spawn_position_check` | none | 2136 | PositionCheck`: may the freshly created mob of type `kind` stand at `pos` (its position, a mob's centre) in `level` for `reason`? Vanilla's two checks are `Mob. |
| `piston_carries_block_entity` | none | 2128 | Whether a piston carries your block `state` at `pos` with its block entity: asked at the last step of `PistonBaseBlock. |
| `crafting_recipe_choice` | none | 1817 | `choice` arrives as 0, the first match, vanilla's; set it to the index of the recipe to make. |
| `light_emission` | dispatch | 1690 | The light the block `state` emits at `pos` in `dimension` (`IBlockExtension. |
| `mob_spawn_placement_check` | none | 1561 | SpawnPlacementCheck`: may the entity type `kind` spawn at `pos` in `level` for `reason`? It is asked after vanilla's own spawn predicate (`SpawnPlacements. |
| `is_piglin_currency` | dispatch | 1444 | isBarterCurrency`)? `currency` arrives with vanilla's answer, whether the stack is a `minecraft:gold_ingot`; set it `true` to make the stack currency, `false` to refuse it (a gold ingot included), or  |
| `empty_contents` | none | 1402 | emptyContents`: `stack` (a bucket of a mod fluid, a jar, a canister) is about to be emptied at `pos`, by `player` (the acting player) who clicked `hit` (the block and face), or by a dispenser (`player |
| `menu_quick_move` | dispatch | 1400 | A player shift-clicked slot `slot` of the menu of the mod block entity at `pos` (`AbstractContainerMenu. |
| `state_for_placement` | dispatch | 1376 | A block is about to take the state it is placed in (`Block. |
| `entity_travel_to_dimension` | none | 1357 | `cause` is why: `nether_portal`, `end_portal` or `end_gateway` for a portal, or `teleport` for a teleport that changes level (`/tp` and `/teleport`, a spectator's teleport to a player in another level |
| `fall_on` | dispatch | 1324 | An entity landed on a block state this part is attached to (`Block. |
| `makes_open_trapdoor_above_climbable` | dispatch | 1318 | Whether an open trapdoor above the block state this part is attached to climbs like a ladder (`IBlockExtension. |
| `respawn_position` | none | 1316 | Where a player whose respawn point is the block `state` at `pos` stands up when they respawn there (`IBlockExtension. |
| `friction` | dispatch | 1302 | The friction of a block state this part is attached to (`IBlockExtension. |
| `is_combine_repairable` | dispatch | 1289 | canCombine`)? `repairable` arrives with vanilla's answer, whether the stack has durability (`minecraft:max_damage` and `minecraft:damage`); set it `true` or `false`. |
| `replay_open_failed` | none | 1283 | A `replay_open` the game accepted opened nothing: `request` is the id the call returned, `recording` the id it was asked for, `error` why: - `Superseded`: a later `replay_open` replaced it before the  |
| `player_changed_dimension` | none | 1271 | Heard once per move, when it has ended: the portal's exit is found and the player stands there (after the destination has loaded), a command's teleport has landed, or a respawn in another level than t |
| `collision_extends_vertically` | dispatch | 1265 | Whether the block state this part is attached to counts as reaching above its own cell to an entity standing on it (`IBlockExtension. |
| `is_primary_item_for` | none | 1253 | `primary` arrives with vanilla's `Enchantment. |
| `is_ladder` | dispatch | 1253 | Whether a living entity climbs the block state this part is attached to (`IBlockExtension. |
| `screen_mouse_scrolled_pre` | none | 1202 | Pre`, vanilla's `Screen. |
| `player_handshake` | none | 1201 | `host` is the server address string the client sent, with whatever a proxy put after the first NUL (a Bedrock bridge's encrypted player data, Forge's marker); change it and the rest of the login and ` |
| `is_scaffolding` | none | 1192 | Whether the block state this part is attached to is scaffolding to a climbing player (`IBlockExtension. |
| `chunk_ticket_level_updated` | none | 1185 | updateChunkScheduling`): a player, a forced chunk, a portal or the dragon fight's arena began or ceased to keep it alive or ticking. |
| `render_worn_equipment` | none | 1169 | Only what Horizon draws for a slot changes: a mob's armour has no trim drawn, a body armour no glint. |
| `living_breathe` | dispatch | 1153 | `can_breathe`, `consume` and `refill` come in as Horizon does it (a mod-free game changes nothing); set them to change this tick. |
| `entity_fluid_travel` | none | 1123 | Set `after_drag` (arrives `None`) to take the step over: the entity then moves by `velocity` as the part leaves it, and its velocity after the move is multiplied by the factors in `after_drag` (`[1, 1 |
| `screen_mouse_button_pressed_pre` | none | 1099 | Pre`, vanilla's `Screen. |
| `apply_enchantments` | none | 1096 | `result` arrives with vanilla's result: a book becomes an enchanted book with the same count and components, then each level is added as `ItemStack. |
| `makes_piglins_neutral` | dispatch | 1055 | makesPiglinsNeutral`: does `stack`, worn by `wearer`, keep calm piglins from targeting it, as gold armour does (`PiglinAi. |
| `sign_changed` | none | 1024 | `pos` in `dimension`, the `front` or back side, and the four `lines` as written, plain text with the formatting codes still in (vanilla strips them afterwards). |
| `build_creative_mode_tab_contents` | none | 1024 | The stacks a mod adds to the creative tab `tab` (`minecraft:ingredients`, or another mod's `<mod id>:<name>`) while the tabs' contents are built (NeoForge's `BuildCreativeModeTabContentsEvent`, during |
| `get_equip_sound` | dispatch | 1021 | equipSound`, `None` for the generic armour sound; a part attached to `stack`'s item may change it to any `namespace:path` id, including one from its own content mod's `assets/<id>/sounds. |
| `beacon_color_multiplier` | none | 1016 | The colour the block `state` at `pos` gives the beam of the beacon at `beacon_pos` (`IBlockExtension. |
| `container_loot_filled` | dispatch | 1015 | Add, replace or remove drops; empty stacks are dropped. |
| `trade_with_villager` | none | 1003 | A mod may change the offer (Bukkit's `PlayerTradeEvent#getTrade` is mutable): `uses`, `max_uses`, `demand`, `special_price_diff`, `price_multiplier`, `xp`. |
| `is_not_replaceable_by_pick_action` | none | 994 | isNotReplaceableByPickAction`: must a pick (the pick-block key) leave `stack`, in hotbar `slot` (0 to 8), where it is? `player` is the player picking. |
| `vanilla_block_shapes` | dispatch | 991 | Entity-context shapes for vanilla blocks, declared in code: push a `mod_api::VanillaBlockShapes` per group of blocks, the same declaration a `data/<id>/horizon/vanilla_block_shapes/<name>. |
| `entity_fluid_vertical` | none | 989 | `speed` arrives as what the tick adds to its vertical velocity (the global `living_fluid_vertical` hook's listeners have already had their say): vanilla's 0. |
| `player_pong` | none | 985 | A guest's client answered a ping (`ServerboundPongPacket`, vanilla's `ServerGamePacketListenerImpl. |
| `xp_repair_ratio` | dispatch | 978 | getXpRepairRatio`: the durability points Mending restores to `stack` per point of experience, where `ExperienceOrb. |
| `on_tree_grow` | dispatch | 971 | A trunk placer is about to place the block under its trunk at `pos`, where the soil `state` this part is attached to stands (`IBlockExtension. |
| `block_speed_factor` | dispatch | 970 | The speed factor of a block state this part is attached to (`Block. |
| `rotate` | dispatch | 957 | A structure template is about to place the block `state` at `pos` turned by `rotation` (`IBlockExtension. |
| `replay_opened` | none | 929 | Heard for every opening, and only once the recording has been read: one that can't be played opens nothing and is not heard of here (a mod's request hears `replay_open_failed`). |
| `block_jump_factor` | dispatch | 929 | The jump factor of a block state this part is attached to (`Block. |
| `register_face_hiding` | none | 924 | Blocks that hide faces of their neighbours, by rule (NeoForge's `IBlockExtension. |
| `screen_key_pressed_post` | none | 915 | Post`, vanilla's `Screen. |
| `screenshot` | none | 910 | An F2 screenshot has been read back, before either PNG is written (`ScreenshotEvent`). |
| `replay_advanced` | none | 903 | A once-a-frame sample of the replay's clock, on a frame it moved: `position_ms` is where it is now, in ms from the recording's start (0 to its length), after th |
| `chunk_load` | dispatch | 900 | Load`): `new` when it was just generated, false when read from the save. |
| `can_stick_to` | dispatch | 895 | Whether the block state this part is attached to sticks to `other`, the state beside it (`IBlockExtension. |
| `screen_char_typed_post` | none | 890 | Post`, vanilla's `Screen. |
| `state_at_viewpoint` | none | 887 | The block state the camera at `viewpoint` sees of the block `state` at `pos` (`IBlockExtension. |
| `tool_modified_state` | none | 882 | The state the block `state` becomes under a tool action (`IBlockExtension. |
| `get_equipment_drop_chance` | none | 879 | byEquipment`; `chance` starts as the chance after the enchantments of the attacker and the victim (`getOriginalChance` and `getDropChance`); change `chance` (1. |
| `block_aux_light` | none | 870 | The extra block light the mod block entity at `pos` gives off without changing its blockstate (NeoForge's `IBlockGetterExtension. |
| `input_key` | dispatch | 869 | `key` is vanilla's name for the physical key (`key. |
| `entity_can_drown_in_fluid` | dispatch | 869 | Both sides; the loop `context`, no `Host`; keep the part pure. |
| `creative_slot` | none | 869 | handleSetCreativeModeSlot`): `slot` is the inventory menu's slot (5 to 8 armour, 9 to 35 the inventory, 36 to 44 the hotbar, 45 the off hand; below 0 is a stack thrown out of the screen, which is drop |

### Named APIs that do not exist in the code

Checked against `crates/horizon-mod-vocab` (hooks, host, parts) and every identifier in `crates/**.rs`. A `Part::method` also has to match the hook's declared scope.

**Event rows whose listed hook is not a declared hook: 4**

- DefaultDataComponentsBoundEvent: `default_components_bound`
- ExtractBlockScreenEffectEvent: `extract_block_screen_effect`
- PlaySoundEvent: `play_sound`
- RegisterSelectItemModelPropertyEvent: `register_select_item_model_property`

**Part methods named but not found: 0**

**Part methods named on the wrong Part type: 0**

**`Host::method` named but not found: 0**

**`hooks/<file>.rs` named but not found: 6**

- IBlockExtension.isSlimeBlock(state): `hooks/block_sticky.rs`
- IBlockExtension.isStickyBlock(state): `hooks/block_sticky.rs`
- IBlockExtension.canStickTo(state, otherState): `hooks/block_sticky.rs`
- IItemExtension.onStopUsing(stack, entity, timeLeft): `hooks/base.rs`
- IItemExtension.onLeftClickEntity(stack, player, entity): `hooks/item_attack.rs`
- IItemExtension.onEntitySwing(stack, entity, hand): `hooks/item_attack.rs`

**snake_case identifiers named in a Covered row that appear nowhere in the code: 3**

- IItemExtension.onLeftClickEntity(stack, player, entity): `item_attack`
- IItemExtension.onEntitySwing(stack, entity, hand): `item_attack`
- IFontExtension.ellipsize(FormattedText, int): `client_text`

**Covered rows whose Horizon cell names no hook, host or Part method (data fields, handles or prose): 50**

- IBlockExtension.hasDynamicLightEmission(state): `BlockProperties.dynamic_light` → `StateFacts.dynamic_light`
- IItemExtension.getDamage(stack): `ItemStack::damage`
- IItemExtension.isDamageable(stack): `ItemResource::damageable(host)`
- IEntityExtension.getPersistentData(): `AttachmentStore`, `AttachmentHolder::Entity`
- IEntityExtension.isPushedByFluid(type): `WorldFluid.can_push_entity`, `FluidTypeProperties.can_push_entity`
- IEntityExtension.canSwimInFluidType(type): `WorldFluid.can_swim`, `FluidTypeProperties.can_swim`
- IEntityExtension.canFluidExtinguish(type): `WorldFluid.can_extinguish`, `FluidTypeProperties.can_extinguish`
- IEntityExtension.getFluidFallDistanceModifier(type): `WorldFluid.fall_distance_modifier`, `FluidTypeProperties.fall_distance_modifier`
- IEntityExtension.canHydrateInFluidType(type): `WorldFluid.can_hydrate`, `FluidTypeProperties.can_hydrate`
- IEntityExtension.getSoundFromFluidType(type, action): `WorldFluid.swim_sound`, `WorldFluid.splash_sound`; bucket sounds `bucket_fill_sound`, `bucket_empty
- IBlockEntityExtension.getPersistentData(): `AttachmentStore`, `AttachmentHolder::BlockEntity`
- IFluidExtension.supportsBoating(state, boat): `WorldFluid.supports_boating`, `FluidTypeProperties.supports_boating`
- IFluidExtension.canHydrate(state, level, pos, farmland): `WorldFluid.can_hydrate`, `FluidTypeProperties.can_hydrate`
- IFluidExtension.canExtinguish(state, level, pos): `WorldFluid.can_extinguish`, `FluidTypeProperties.can_extinguish`
- IKeyMappingExtension.getKey(): `RegisteredKeyBind::key`
- IKeyMappingExtension.getKeyConflictContext(): `RegisteredKeyBind::context`
- IKeyMappingExtension.getDefaultKeyModifier(): `RegisteredKeyBind::default_modifiers`
- IKeyMappingExtension.getDisplayName(): `RegisteredKeyBind::label`
- IClientFluidTypeExtensions.getRenderOverlayTexture(Minecraft): fluid file `screen_overlay` (`FluidLook::screen_overlay`)
- IClientMobEffectExtensions.isVisibleInInventory(MobEffectInstance): mob effect file `hidden_in_inventory`
- IClientMobEffectExtensions.isVisibleInGui(MobEffectInstance): mob effect file `hidden_in_hud`
- IAttributeExtension.getBaseId(): `AttributeTooltip::base_modifier`
- IFluidStateExtension.supportsBoating(AbstractBoat): `WorldFluid.supports_boating`
- IFluidStateExtension.getBlockPathType(BlockGetter, BlockPos, Mob, boolean): `WorldFluid.path_type`
- IFluidStateExtension.canHydrate(BlockGetter, BlockState, BlockPos): `WorldFluid.can_hydrate`
- IFluidStateExtension.canExtinguish(BlockGetter, BlockPos): `WorldFluid.can_extinguish`
- IFriendlyByteBufExtension.readArray(IntFunction<T[]>, StreamDecoder<? super FriendlyByteBuf, T>): `PayloadReader::list(limit, read)`
- IFriendlyByteBufExtension.writeByte(byte): `PayloadWriter` integer writers
- IFriendlyByteBufExtension.readMap(StreamDecoder<? super FriendlyByteBuf, K>, BiFunction<FriendlyByteBuf, K, V>): `PayloadReader::map(limit, key, value)`
- IFriendlyByteBufExtension.writeMap(Map<K, V>, StreamEncoder<? super FriendlyByteBuf, K>, TriConsumer<FriendlyByteBuf, K, V>): `PayloadWriter::map(entries, limit, key, value)`
- IHolderExtension.getKey(): `RegistryEntry::id`, `key.id(host)`
- IHolderExtension.key(): `RegistryEntry::id`, `key.id(host)`
- IHolderExtension.keyOrNull(): `RegistryEntry::id`, `key.id(host)`
- IItemPropertiesExtensions.component(Supplier<? extends DataComponentType<T>>, T): content item `components` patch (`crates/horizon-mod-package/src/content.rs`)
- IItemStackExtension.getCapability(ItemCapability<T, Void>): `place.capability(host, &ITEM_ITEMS)`
- ILevelExtension.getSessionData(): `AttachmentType` with no codec on `Holder::Level`
- ILevelExtension.getCapability(BlockCapability<T, C>, BlockPos, C): `LevelRef::capability(host, &KEY, pos, side)`
- ILevelExtension.getCapability(BlockCapability<T, C>, BlockPos, BlockState, BlockEntity, C): `LevelRef::capability`
- ILevelExtension.getCapability(BlockCapability<T, Void>, BlockPos): `LevelRef::capability`
- ILevelExtension.getCapability(BlockCapability<T, Void>, BlockPos, BlockState, BlockEntity): `LevelRef::capability`
- ILevelExtension.invalidateCapabilities(BlockPos): `LevelRef::invalidate_capabilities(host, pos)`
- ILevelExtension.invalidateCapabilities(ChunkPos): `LevelRef::invalidate_chunk_capabilities(host, [chunk_x, chunk_z])`
- ILevelExtension.getDescriptionKey(): `LevelRef::description_key(host)`
- ILevelExtension.getDescription(): `LevelRef::description(host)`
- IMinecraftServerExtension.getSessionData(): `AttachmentType` with no codec on `Holder::Level`
- IServerCommonPacketListenerExtension.send(CustomPacketPayload): `PlayerRef::send_payload`, typed `Payload::send`
- IServerCommonPacketListenerExtension.send(CustomPacketPayload, ChannelFutureListener): `PlayerRef::send_payload_tracked`, `PlayerRef::payload_send_status`
- IServerGamePacketListenerExtension.sendBundled(CustomPacketPayload...): `PlayerRef::send_payloads_bundled`
- IServerGamePacketListenerExtension.sendBundled(Iterable<CustomPacketPayload>): `PlayerRef::send_payloads_bundled`
- IRegistryExtension.getKeyOrNull(T): `RegistryEntry::id`, `key.id(host)`

