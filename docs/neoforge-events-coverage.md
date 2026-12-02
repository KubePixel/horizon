# Every NeoForge event and Horizon

All 389 concrete event classes of NeoForge 26.3.0.101, and how a Horizon mod answers each.
Generated: `python tools/neoforge_api_list.py`, then
`cargo run -p horizon-port-pack --example event_coverage -- E:/Horizon/neoforge-api/events.txt > E:/Horizon/neoforge-api/coverage.tsv`,
then the script again. The answers come from the port tool's tables (`crates/horizon-port-pack/src/events.rs`)
and the hooks' `neoforge` labels; [neoforge-events.md](modding/src/reference/neoforge-events.md) explains the routes.

**382 answered, 7 not quite, 0 missing.**

| Event | Status | Horizon |
| --- | --- | --- |
| `PlayerDestroyItemEvent` | 🟡 not quite | player_destroy_item |
| `PlayerNegotiationEvent` | 🟡 not quite | player_login, player_login_profile |
| `RegisterClientExtensionsEvent` | 🟡 not quite | fluid files (sprite, tint), register_fluid_models, compute_fog_color, render_fog, get_arm_pose, play_hit_sound, play_break_sound, add_hit_effects, add_destroy_effects, should_bob_as_entity, should_spread_as_entity, armor_layer_tint, armor_layer_texture, first_person_overlay, scope_overlay_texture, render_hand, item_tooltip (Text font), register_special_model_renderer, equipment assets (data), mob effect files (hidden_in_hud, hidden_in_inventory), effect_hud_icon, effect_inventory_icon, effect_inventory_text |
| `RegisterCustomEnvironmentEffectRendererEvent` | 🟡 not quite | sky_environment, render_level_stage, render_fog |
| `RegisterFeatureRenderersEvent` | 🟡 not quite | submit_custom_geometry, register_entity_renderers, block entity drawing parts |
| `RegisterPictureInPictureRenderersEvent` | 🟡 not quite | DrawContext::entity, register_special_model_renderer, screen_render_post |
| `RegisterRecipeBookSearchCategoriesEvent` | 🟡 not quite | recipe_book_categories |
| `AddAttributeTooltipsEvent` | ✅ hook | add_attribute_tooltips |
| `AddClientReloadListenersEvent` | ✅ hook | add_client_reload_listeners |
| `AddPackFindersEvent` | ✅ hook | data_pack_files, add_pack_finders |
| `AddSectionGeometryEvent` | ✅ hook | add_section_geometry |
| `AddServerReloadListenersEvent` | ✅ hook | add_server_reload_listeners |
| `AdvancementEvent.AdvancementEarnEvent` | ✅ hook | player_advancement_done |
| `AdvancementEvent.AdvancementProgressEvent` | ✅ hook | player_advancement_progress |
| `AlterGroundEvent` | ✅ hook | alter_ground |
| `AnimalTameEvent` | ✅ hook | animal_tame |
| `AnvilCraftEvent.Post` | ✅ hook | anvil_craft_post |
| `AnvilCraftEvent.Pre` | ✅ hook | anvil_craft_pre |
| `AnvilUpdateEvent` | ✅ hook | anvil_update |
| `ArmorHurtEvent` | ✅ hook | armor_hurt |
| `ArrowLooseEvent` | ✅ hook | arrow_loose |
| `ArrowNockEvent` | ✅ hook | arrow_nock |
| `AttackEntityEvent` | ✅ hook | attack_entity, client_attack_target |
| `BabyEntitySpawnEvent` | ✅ hook | baby_entity_spawn |
| `BlockDropsEvent` | ✅ hook | loot_drops, block_drops |
| `BlockEntityTypeAddBlocksEvent` | ✅ hook | block_entity_type_add_blocks |
| `BlockEvent.BlockToolModificationEvent` | ✅ hook | block_tool_modification |
| `BlockEvent.EntityMultiPlaceEvent` | ✅ hook | entity_place |
| `BlockEvent.EntityPlaceEvent` | ✅ hook | entity_place |
| `BlockEvent.FarmlandTrampleEvent` | ✅ hook | farmland_trample |
| `BlockEvent.FluidPlaceBlockEvent` | ✅ hook | fluid_place_block |
| `BlockEvent.NeighborNotifyEvent` | ✅ hook | neighbor_notify |
| `BlockEvent.PortalSpawnEvent` | ✅ hook | portal_spawn |
| `BlockGrowFeatureEvent` | ✅ hook | block_grow_feature |
| `BonemealEvent` | ✅ hook | bonemeal |
| `BreakBlockEvent` | ✅ hook | break_block |
| `BuildCreativeModeTabContentsEvent` | ✅ hook | build_creative_mode_tab_contents |
| `CalculateDetachedCameraDistanceEvent` | ✅ hook | camera_distance |
| `CalculatePlayerTurnEvent` | ✅ hook | calculate_player_turn |
| `CanContinueSleepingEvent` | ✅ hook | can_continue_sleeping |
| `CanPlayerSleepEvent` | ✅ hook | can_player_sleep |
| `ChunkDataEvent.Load` | ✅ hook | chunk_data_load |
| `ChunkDataEvent.Save` | ✅ hook | chunk_data_save |
| `ChunkEvent.Load` | ✅ hook | chunk_load, client_chunk_load |
| `ChunkEvent.Unload` | ✅ hook | chunk_unload, client_chunk_unload |
| `ChunkTicketLevelUpdatedEvent` | ✅ hook | chunk_ticket_level_updated |
| `ChunkWatchEvent.Sent` | ✅ hook | chunk_sent |
| `ChunkWatchEvent.UnWatch` | ✅ hook | chunk_unwatch |
| `ChunkWatchEvent.Watch` | ✅ hook | chunk_watch |
| `ClientChatEvent` | ✅ hook | client_chat |
| `ClientChatReceivedEvent` | ✅ hook | client_chat_received |
| `ClientChatReceivedEvent.Player` | ✅ hook | client_chat_received |
| `ClientChatReceivedEvent.System` | ✅ hook | client_chat_received |
| `ClientInformationUpdatedEvent` | ✅ hook | client_information_updated |
| `ClientPauseChangeEvent.Post` | ✅ hook | client_pause_change_post |
| `ClientPauseChangeEvent.Pre` | ✅ hook | client_pause_change_pre |
| `ClientPlayerChangeGameTypeEvent` | ✅ hook | client_player_change_game_type |
| `ClientPlayerNetworkEvent.Clone` | ✅ hook | client_player_clone |
| `ClientPlayerNetworkEvent.LoggingIn` | ✅ hook | client_player_logging_in |
| `ClientPlayerNetworkEvent.LoggingOut` | ✅ hook | client_player_logging_out, client_disconnecting |
| `ClientResourceLoadFinishedEvent` | ✅ hook | client_resources_reloaded |
| `ClientStartedEvent` | ✅ hook | client_started |
| `ClientStoppedEvent` | ✅ hook | client_stopped |
| `ClientStoppingEvent` | ✅ hook | client_stopping |
| `ClientTickEvent.Post` | ✅ hook | client_tick_post |
| `ClientTickEvent.Pre` | ✅ hook | client_tick_pre |
| `CommandEvent` | ✅ hook | player_command |
| `ComputeFovModifierEvent` | ✅ hook | compute_fov_modifier |
| `ConfigureMainRenderTargetEvent` | ✅ hook | configure_main_render_target |
| `CreateFluidSourceEvent` | ✅ hook | create_fluid_source |
| `CriticalHitEvent` | ✅ hook | critical_hit |
| `CropGrowEvent.Post` | ✅ hook | crop_grow_post |
| `CropGrowEvent.Pre` | ✅ hook | crop_grow_pre |
| `CustomClickActionEvent` | ✅ hook | custom_click_action |
| `CustomizeGuiOverlayEvent.BossEventProgress` | ✅ hook | customize_boss_event_progress |
| `CustomizeGuiOverlayEvent.Chat` | ✅ hook | customize_chat_overlay |
| `DataMapsUpdatedEvent` | ✅ hook | data_maps_updated |
| `DefaultDataComponentsBoundEvent` | ✅ hook | default_components_bound |
| `DifficultyChangeEvent` | ✅ hook | difficulty_changed |
| `EffectParticleModificationEvent` | ✅ hook | effect_particle_modification |
| `EnchantedBlockLootEvent` | ✅ hook | enchanted_block_loot |
| `EnchantedEntityLootEvent` | ✅ hook | enchanted_entity_loot |
| `EnchantmentLevelSetEvent` | ✅ hook | enchantment_level_set |
| `EndermanAngerEvent` | ✅ hook | enderman_anger |
| `EntityEvent.EnteringSection` | ✅ hook | entity_entering_section |
| `EntityEvent.EntityConstructing` | ✅ hook | entity_constructing |
| `EntityEvent.Size` | ✅ hook | entity_size |
| `EntityInvulnerabilityCheckEvent` | ✅ hook | entity_invulnerability_check |
| `EntityJoinLevelEvent` | ✅ hook | mob_spawned, entity_join_level |
| `EntityLeaveLevelEvent` | ✅ hook | entity_leave_level |
| `EntityMobGriefingEvent` | ✅ hook | entity_mob_griefing |
| `EntityMountEvent` | ✅ hook | entity_mount |
| `EntityRenderersEvent.AddLayers` | ✅ hook | register_entity_layers |
| `EntityRenderersEvent.CreateSkullModels` | ✅ hook | create_skull_models |
| `EntityRenderersEvent.RegisterLayerDefinitions` | ✅ hook | register_layer_definitions |
| `EntityRenderersEvent.RegisterRenderers` | ✅ hook | block_entity_submit, register_entity_renderers |
| `EntityStruckByLightningEvent` | ✅ hook | entity_struck_by_lightning |
| `EntityTeleportEvent.EnderEntity` | ✅ hook | ender_entity_teleport |
| `EntityTeleportEvent.EnderPearl` | ✅ hook | ender_pearl_teleport |
| `EntityTeleportEvent.ItemConsumption` | ✅ hook | item_consumption_teleport |
| `EntityTeleportEvent.SpreadPlayersCommand` | ✅ hook | spread_players_teleport |
| `EntityTeleportEvent.TeleportCommand` | ✅ hook | teleport_command |
| `EntityTickEvent.Post` | ✅ hook | entity_tick_post |
| `EntityTickEvent.Pre` | ✅ hook | entity_tick_pre |
| `EntityTravelToDimensionEvent` | ✅ hook | entity_travel_to_dimension |
| `ExplosionEvent.Detonate` | ✅ hook | explosion_detonate |
| `ExplosionEvent.Start` | ✅ hook | explosion_start |
| `ExplosionKnockbackEvent` | ✅ hook | explosion_knockback |
| `ExtendPoiTypesEvent` | ✅ hook | extend_poi_types |
| `ExtractBlockOutlineRenderStateEvent` | ✅ hook | block_highlight |
| `ExtractBlockScreenEffectEvent` | ✅ hook | extract_block_screen_effect |
| `ExtractLevelRenderStateEvent` | ✅ hook | extract_level_render_state |
| `FinalizeSpawnEvent` | ✅ hook | mob_spawned, finalize_spawn |
| `FlipFrameEvent` | ✅ hook | flip_frame |
| `FluidTooltipEvent` | ✅ hook | fluid_tooltip |
| `GameRuleChangedEvent` | ✅ hook | game_rule_changed |
| `GameShuttingDownEvent` | ✅ hook | game_shutting_down |
| `GatherEffectScreenTooltipsEvent` | ✅ hook | gather_effect_screen_tooltips |
| `GatherSkippedAttributeTooltipsEvent` | ✅ hook | gather_skipped_attribute_tooltips |
| `GetEnchantmentLevelEvent` | ✅ hook | get_enchantment_level, get_enchantment_level_for |
| `GetEquipmentDropChanceEvent` | ✅ hook | get_equipment_drop_chance |
| `GrindstoneEvent.OnPlaceItem` | ✅ hook | grindstone_place |
| `GrindstoneEvent.OnTakeItem` | ✅ hook | grindstone_take |
| `InputEvent.InteractionKeyMappingTriggered` | ✅ hook | interaction_key_mapping_triggered, key_mapping_pre |
| `InputEvent.Key` | ✅ hook | input_key, key_mapping_pre |
| `InputEvent.MouseButton.Post` | ✅ hook | mouse_button_post |
| `InputEvent.MouseButton.Pre` | ✅ hook | mouse_button_pre |
| `InputEvent.MouseScrollingEvent` | ✅ hook | mouse_scrolling |
| `ItemAttributeModifierEvent` | ✅ hook | item_attribute_modifier |
| `ItemEntityPickupEvent.Post` | ✅ hook | item_picked_up_post |
| `ItemEntityPickupEvent.Pre` | ✅ hook | item_picked_up |
| `ItemExpireEvent` | ✅ hook | item_expire |
| `ItemFishedEvent` | ✅ hook | item_fished |
| `ItemStackedOnOtherEvent` | ✅ hook | item_stacked_on_other |
| `ItemTooltipEvent` | ✅ hook | tooltip, item_tooltip |
| `ItemTossEvent` | ✅ hook | item_toss |
| `LevelEvent.CreateSpawnPosition` | ✅ hook | create_spawn_position |
| `LevelEvent.Load` | ✅ hook | level_load, client_level_load |
| `LevelEvent.PotentialSpawns` | ✅ hook | potential_spawns |
| `LevelEvent.Save` | ✅ hook | level_save |
| `LevelEvent.Unload` | ✅ hook | level_unload, client_level_unload |
| `LevelTickEvent.Post` | ✅ hook | level_tick_post |
| `LevelTickEvent.Pre` | ✅ hook | level_tick_pre |
| `LivingBreatheEvent` | ✅ hook | living_breathe |
| `LivingChangeTargetEvent` | ✅ hook | living_change_target |
| `LivingConversionEvent.Post` | ✅ hook | living_conversion_post |
| `LivingConversionEvent.Pre` | ✅ hook | living_conversion_pre |
| `LivingDamageEvent.Post` | ✅ hook | living_damage_post |
| `LivingDamageEvent.Pre` | ✅ hook | living_damage_pre |
| `LivingDeathEvent` | ✅ hook | player_died, mob_killed, mob_died, living_death |
| `LivingDestroyBlockEvent` | ✅ hook | living_destroy_block |
| `LivingDropsEvent` | ✅ hook | loot_drops, living_drops |
| `LivingDrownEvent` | ✅ hook | living_drown |
| `LivingEntityUseItemEvent.Finish` | ✅ hook | living_entity_use_item_finish |
| `LivingEntityUseItemEvent.Start` | ✅ hook | living_entity_use_item_start |
| `LivingEntityUseItemEvent.Stop` | ✅ hook | living_entity_use_item_stop, release_using |
| `LivingEntityUseItemEvent.Tick` | ✅ hook | living_entity_use_item_tick, on_use_tick |
| `LivingEquipmentChangeEvent` | ✅ hook | living_equipment_change |
| `LivingEvent.LivingJumpEvent` | ✅ hook | living_jump |
| `LivingEvent.LivingVisibilityEvent` | ✅ hook | living_visibility |
| `LivingExperienceDropEvent` | ✅ hook | living_experience_drop |
| `LivingFallEvent` | ✅ hook | living_fall, fall_on |
| `LivingGetProjectileEvent` | ✅ hook | living_get_projectile |
| `LivingHealEvent` | ✅ hook | living_heal |
| `LivingIncomingDamageEvent` | ✅ hook | living_incoming_damage |
| `LivingKnockBackEvent` | ✅ hook | living_knockback |
| `LivingShieldBlockEvent` | ✅ hook | living_shield_block |
| `LivingSwapItemsEvent.Hands` | ✅ hook | player_swap_hands |
| `LivingUseTotemEvent` | ✅ hook | living_use_totem |
| `LootTableLoadEvent` | ✅ hook | loot_table_load |
| `MobDespawnEvent` | ✅ hook | mob_despawn |
| `MobEffectEvent.Added` | ✅ hook | mob_effect_added, mob_effect_added_detail |
| `MobEffectEvent.Applicable` | ✅ hook | mob_effect_applicable |
| `MobEffectEvent.Expired` | ✅ hook | mob_effect_expired |
| `MobEffectEvent.Remove` | ✅ hook | mob_effect_remove |
| `MobSpawnEvent.PositionCheck` | ✅ hook | mob_spawn_position_check |
| `MobSpawnEvent.SpawnPlacementCheck` | ✅ hook | mob_spawn_placement_check |
| `MobSplitEvent` | ✅ hook | mob_split |
| `ModMismatchEvent` | ✅ hook | mod_mismatch |
| `ModelEvent.BakingCompleted` | ✅ hook | model_baking_completed |
| `ModelEvent.ModifyBakingResult` | ✅ hook | modify_baking_result |
| `ModelEvent.RegisterLoaders` | ✅ hook | register_model_loaders |
| `ModelEvent.RegisterStandalone` | ✅ hook | standalone_models |
| `ModifyCustomSpawnersEvent` | ✅ hook | modify_custom_spawners, custom_spawner_tick |
| `ModifyDefaultComponentsEvent` | ✅ hook | modify_default_components |
| `MovementInputUpdateEvent` | ✅ hook | movement_input |
| `NoteBlockEvent.Change` | ✅ hook | note_block_change |
| `NoteBlockEvent.Play` | ✅ hook | note_block_play |
| `OnDatapackSyncEvent` | ✅ hook | datapack_sync |
| `PermissionsChangedEvent` | ✅ hook | permissions_changed |
| `PistonEvent.Post` | ✅ hook | piston_post |
| `PistonEvent.Pre` | ✅ hook | piston_pre |
| `PlayLevelSoundEvent.AtEntity` | ✅ hook | play_level_sound_at_entity |
| `PlayLevelSoundEvent.AtPosition` | ✅ hook | play_level_sound_at_position |
| `PlaySoundEvent` | ✅ hook | play_sound |
| `PlaySoundSourceEvent` | ✅ hook | play_sound_source |
| `PlayStreamingSourceEvent` | ✅ hook | play_streaming_source |
| `PlayerBrewedPotionEvent` | ✅ hook | player_brewed_potion |
| `PlayerContainerEvent.Close` | ✅ hook | menu_closed, player_container_close |
| `PlayerContainerEvent.Open` | ✅ hook | player_container_open |
| `PlayerEnchantItemEvent` | ✅ hook | player_enchant_item |
| `PlayerEvent.BreakSpeed` | ✅ hook | player_break_speed |
| `PlayerEvent.Clone` | ✅ hook | player_clone |
| `PlayerEvent.HarvestCheck` | ✅ hook | player_harvest_check |
| `PlayerEvent.ItemCraftedEvent` | ✅ hook | item_crafted |
| `PlayerEvent.ItemSmeltedEvent` | ✅ hook | item_smelted |
| `PlayerEvent.ItemSmithedEvent` | ✅ hook | player_item_smithed |
| `PlayerEvent.LoadFromFile` | ✅ hook | player_load_from_file |
| `PlayerEvent.NameFormat` | ✅ hook | player_name_format |
| `PlayerEvent.PlayerChangeGameModeEvent` | ✅ hook | player_game_mode_changed |
| `PlayerEvent.PlayerChangedDimensionEvent` | ✅ hook | player_changed_dimension |
| `PlayerEvent.PlayerLoggedInEvent` | ✅ hook | player_logged_in |
| `PlayerEvent.PlayerLoggedOutEvent` | ✅ hook | player_logged_out |
| `PlayerEvent.PlayerRespawnEvent` | ✅ hook | player_respawned |
| `PlayerEvent.SaveToFile` | ✅ hook | player_save_to_file |
| `PlayerEvent.StartTracking` | ✅ hook | player_start_tracking |
| `PlayerEvent.StopTracking` | ✅ hook | player_stop_tracking |
| `PlayerEvent.TabListNameFormat` | ✅ hook | player_tab_list_name_format |
| `PlayerFlyableFallEvent` | ✅ hook | player_flyable_fall |
| `PlayerHeartTypeEvent` | ✅ hook | player_heart_type |
| `PlayerInteractEvent.EntityInteract` | ✅ hook | entity_interact |
| `PlayerInteractEvent.LeftClickBlock` | ✅ hook | left_click_block |
| `PlayerInteractEvent.LeftClickEmpty` | ✅ hook | left_click_empty |
| `PlayerInteractEvent.RightClickBlock` | ✅ hook | right_click_block |
| `PlayerInteractEvent.RightClickEmpty` | ✅ hook | right_click_empty |
| `PlayerInteractEvent.RightClickItem` | ✅ hook | use_item, right_click_item |
| `PlayerRespawnPositionEvent` | ✅ hook | player_respawn_position |
| `PlayerSetSpawnEvent` | ✅ hook | player_set_spawn |
| `PlayerSpawnPhantomsEvent` | ✅ hook | player_spawn_phantoms |
| `PlayerSwitchHotbarSlotEvent.Post` | ✅ hook | player_switch_hotbar_slot_post |
| `PlayerSwitchHotbarSlotEvent.Pre` | ✅ hook | player_switch_hotbar_slot_pre |
| `PlayerTickEvent.Post` | ✅ hook | player_tick_post |
| `PlayerTickEvent.Pre` | ✅ hook | player_tick_pre |
| `PlayerWakeUpEvent` | ✅ hook | player_bed_leave |
| `PlayerXpEvent.LevelChange` | ✅ hook | player_xp_level_change |
| `PlayerXpEvent.PickupXp` | ✅ hook | pickup_xp |
| `PlayerXpEvent.XpChange` | ✅ hook | player_xp_change |
| `PotionBrewEvent.Post` | ✅ hook | potion_brew_post |
| `PotionBrewEvent.Pre` | ✅ hook | potion_brew_pre |
| `ProjectileImpactEvent` | ✅ hook | projectile_impact |
| `RecipesReceivedEvent` | ✅ hook | recipes_received |
| `RegisterBlockStateModels` | ✅ hook | register_block_state_models |
| `RegisterCauldronFluidContentEvent` | ✅ hook | register_cauldron_fluid_content |
| `RegisterCauldronInteractionEvent.Interaction` | ✅ hook | register_cauldron_interaction |
| `RegisterClientCommandsEvent` | ✅ hook | register_client_commands |
| `RegisterClientTooltipComponentFactoriesEvent` | ✅ hook | tooltip_component, tooltip_component_draw |
| `RegisterColorHandlersEvent.BlockTintSources` | ✅ hook | register_block_tint_sources |
| `RegisterColorHandlersEvent.ColorResolvers` | ✅ hook | register_color_resolvers |
| `RegisterColorHandlersEvent.ItemTintSources` | ✅ hook | item_tint_source, register_item_tint_sources |
| `RegisterCommandsEvent` | ✅ hook | register_commands |
| `RegisterConditionalItemModelPropertyEvent` | ✅ hook | item_model_property |
| `RegisterDataMapTypesEvent` | ✅ hook | data_map_types |
| `RegisterDebugEntriesEvent` | ✅ hook | debug_entry_lines, register_debug_entries |
| `RegisterDebugRenderersEvent` | ✅ hook | debug_renderer_draw, register_debug_renderers |
| `RegisterDimensionTransitionScreenEvent` | ✅ hook | dimension_transition_screen_draw, register_dimension_transition_screen |
| `RegisterEntitySpectatorShadersEvent` | ✅ hook | register_entity_spectator_shaders |
| `RegisterEvent` | ✅ hook | component_types, enchant_effect, loot_function, loot_condition, blocks, items, map_decoration_types, register_enchantment_damage_effects, register_load_conditions, register_villager_professions |
| `RegisterFluidModelsEvent` | ✅ hook | register_fluid_models |
| `RegisterGameTestsEvent` | ✅ hook | register_game_tests |
| `RegisterGuiLayersEvent` | ✅ hook | register_gui_layers |
| `RegisterItemModelsEvent` | ✅ hook | register_item_models |
| `RegisterJsonAnimationTypesEvent` | ✅ hook | register_json_animation_types |
| `RegisterMapDecorationRenderersEvent` | ✅ hook | map_decoration_draw |
| `RegisterMenuScreensEvent` | ✅ hook | menu_screen |
| `RegisterParticleGroupsEvent` | ✅ hook | register_particle_groups |
| `RegisterParticleProvidersEvent` | ✅ hook | register_particle_providers |
| `RegisterPresetEditorsEvent` | ✅ hook | register_preset_editors |
| `RegisterRangeSelectItemModelPropertyEvent` | ✅ hook | item_model_range_property, register_range_select_item_model_property |
| `RegisterRecipePropertiesEvent` | ✅ hook | recipe_property_sets |
| `RegisterRenderPipelinesEvent` | ✅ hook | register_render_pipelines |
| `RegisterRenderStateModifiersEvent` | ✅ hook | extract_entity_render_state |
| `RegisterSelectItemModelPropertyEvent` | ✅ hook | item_model_select_property, register_select_item_model_property |
| `RegisterSpecialModelRendererEvent` | ✅ hook | register_special_model_renderer |
| `RegisterSpriteSourcesEvent` | ✅ hook | register_sprite_sources |
| `RegisterTextureAtlasesEvent` | ✅ hook | register_texture_atlases |
| `RenderArmEvent` | ✅ hook | render_arm |
| `RenderFrameEvent.Post` | ✅ hook | render_frame_post |
| `RenderFrameEvent.Pre` | ✅ hook | render_frame_pre |
| `RenderGuiEvent.Post` | ✅ hook | gui_render_post, render_gui_post |
| `RenderGuiEvent.Pre` | ✅ hook | render_gui_pre |
| `RenderGuiLayerEvent.Post` | ✅ hook | gui_layer_post, gui_layer_draw |
| `RenderGuiLayerEvent.Pre` | ✅ hook | health_hud, gui_layer_pre, gui_layer_draw |
| `RenderHandEvent` | ✅ hook | render_hand, hand_drawn |
| `RenderItemInFrameEvent` | ✅ hook | render_item_in_frame |
| `RenderLevelStageEvent.AfterLevel` | ✅ hook | world_drawn |
| `RenderLevelStageEvent.AfterOpaqueBlocks` | ✅ hook | render_level_stage |
| `RenderLevelStageEvent.AfterOpaqueFeatures` | ✅ hook | render_level_stage |
| `RenderLevelStageEvent.AfterSky` | ✅ hook | render_level_stage |
| `RenderLevelStageEvent.AfterTranslucentBlocks` | ✅ hook | render_level_stage |
| `RenderLevelStageEvent.AfterTranslucentFeatures` | ✅ hook | render_level_stage |
| `RenderLevelStageEvent.AfterTranslucentParticles` | ✅ hook | render_level_stage |
| `RenderLevelStageEvent.AfterWeather` | ✅ hook | render_level_stage |
| `RenderLevelStageEvent.OitTranslucent` | ✅ hook | render_level_stage |
| `RenderNameTagEvent.CanRender` | ✅ hook | render_name_tag |
| `RenderNameTagEvent.DoRender` | ✅ hook | render_name_tag |
| `RenderTooltipEvent.GatherComponents` | ✅ hook | render_tooltip_gather_components |
| `RenderTooltipEvent.Pre` | ✅ hook | render_tooltip_pre |
| `RenderTooltipEvent.Texture` | ✅ hook | render_tooltip_texture |
| `ScreenEvent.CharacterTyped.Post` | ✅ hook | screen_char_typed_post |
| `ScreenEvent.CharacterTyped.Pre` | ✅ hook | screen_char_typed_pre |
| `ScreenEvent.Closing` | ✅ hook | screen_closing |
| `ScreenEvent.Init.Post` | ✅ hook | screen_init_post |
| `ScreenEvent.Init.Pre` | ✅ hook | screen_init_pre |
| `ScreenEvent.KeyPressed.Post` | ✅ hook | screen_key_pressed_post |
| `ScreenEvent.KeyPressed.Pre` | ✅ hook | screen_key_pressed_pre |
| `ScreenEvent.KeyReleased.Post` | ✅ hook | screen_key_released_post |
| `ScreenEvent.KeyReleased.Pre` | ✅ hook | screen_key_released_pre |
| `ScreenEvent.MouseButtonPressed.Post` | ✅ hook | screen_mouse_button_pressed_post |
| `ScreenEvent.MouseButtonPressed.Pre` | ✅ hook | screen_mouse_button_pressed_pre |
| `ScreenEvent.MouseButtonReleased.Post` | ✅ hook | screen_mouse_button_released_post |
| `ScreenEvent.MouseButtonReleased.Pre` | ✅ hook | screen_mouse_button_released_pre |
| `ScreenEvent.MouseDragged.Post` | ✅ hook | screen_mouse_dragged_post |
| `ScreenEvent.MouseDragged.Pre` | ✅ hook | screen_mouse_dragged_pre |
| `ScreenEvent.MouseScrolled.Post` | ✅ hook | screen_mouse_scrolled_post |
| `ScreenEvent.MouseScrolled.Pre` | ✅ hook | screen_mouse_scrolled_pre |
| `ScreenEvent.Opening` | ✅ hook | screen_opening |
| `ScreenEvent.Preedit.Post` | ✅ hook | screen_preedit_post |
| `ScreenEvent.Preedit.Pre` | ✅ hook | screen_preedit_pre |
| `ScreenEvent.Render.Background` | ✅ hook | screen_render_background |
| `ScreenEvent.Render.Foreground` | ✅ hook | screen_render_foreground |
| `ScreenEvent.Render.Post` | ✅ hook | screen_render_post |
| `ScreenEvent.Render.Pre` | ✅ hook | screen_render_pre, screen_transparent_background |
| `ScreenEvent.RenderInventoryMobEffects` | ✅ hook | screen_render_inventory_mob_effects |
| `ScreenshotEvent` | ✅ hook | screenshot |
| `SelectMusicEvent` | ✅ hook | music |
| `ServerAboutToStartEvent` | ✅ hook | server_about_to_start |
| `ServerChatEvent` | ✅ hook | server_chat |
| `ServerStartedEvent` | ✅ hook | world_lifecycle, server_started |
| `ServerStartingEvent` | ✅ hook | world_lifecycle, server_starting |
| `ServerStoppedEvent` | ✅ hook | world_lifecycle, server_stopped |
| `ServerStoppingEvent` | ✅ hook | world_lifecycle, server_stopping |
| `ServerTickEvent.Post` | ✅ hook | server_tick |
| `ServerTickEvent.Pre` | ✅ hook | server_tick |
| `SleepFinishedTimeEvent` | ✅ hook | sleep_finished_time |
| `SoundEngineLoadEvent` | ✅ hook | sound_engine_load |
| `SpawnClusterSizeEvent` | ✅ hook | mob_spawn_cluster_size |
| `StatAwardEvent` | ✅ hook | player_stat_award |
| `SubmitCustomGeometryEvent` | ✅ hook | submit_custom_geometry |
| `SweepAttackEvent` | ✅ hook | sweep_attack |
| `TagsUpdatedEvent.ClientPacketReceived` | ✅ hook | tags_updated |
| `TagsUpdatedEvent.ServerDataLoad` | ✅ hook | tags_updated |
| `TextureAtlasStitchedEvent` | ✅ hook | texture_atlas_stitched |
| `ToastAddEvent` | ✅ hook | toast_add |
| `TradeWithVillagerEvent` | ✅ hook | trade_with_villager |
| `UseItemOnBlockEvent` | ✅ hook | use_on, use_item_on_block |
| `VanillaGameEvent` | ✅ hook | vanilla_game_event |
| `ViewportEvent.ComputeCameraAngles` | ✅ hook | camera_shake, camera_pose, camera_roll |
| `ViewportEvent.ComputeFogColor` | ✅ hook | compute_fog_color |
| `ViewportEvent.ComputeFov` | ✅ hook | compute_fov |
| `ViewportEvent.RenderFog` | ✅ hook | render_fog |
| `VillageSiegeEvent` | ✅ hook | village_siege |
| `WindowResizeEvent` | ✅ hook | window_resize |
| `XpOrbTargetingEvent` | ✅ hook | xp_orb_targeting |
| `EntityTeleportEvent` | ✅ another phase's hook | ender_entity_teleport, ender_pearl_teleport, item_consumption_teleport, spread_players_teleport, teleport_command |
| `LivingEntityUseItemEvent` | ✅ another phase's hook | living_entity_use_item_finish, living_entity_use_item_start, living_entity_use_item_stop, living_entity_use_item_tick, on_use_tick, release_using |
| `PlayLevelSoundEvent` | ✅ another phase's hook | play_level_sound_at_entity, play_level_sound_at_position |
| `PlayerContainerEvent` | ✅ another phase's hook | menu_closed, player_container_close, player_container_open |
| `TagsUpdatedEvent` | ✅ another phase's hook | tags_updated |
| `EntityAttributeCreationEvent` | ✅ mod API | Registrar::declare_entity_attributes |
| `EntityAttributeModificationEvent` | ✅ mod API | Registrar::modify_entity_attributes |
| `InitializeClientRegistriesEvent` | ✅ mod API | Registrar::declare_mod_registry (a registry exists on both sides once registration seals; client-only state in client_setup) |
| `ModifyRegistriesEvent` | ✅ mod API | Registrar::add_registry_alias (callbacks: ModRegistry::entries once registration seals) |
| `NewDatapackRegistryEvent` | ✅ mod API | Registrar::declare_datapack_registry |
| `NewRegistryEvent` | ✅ mod API | ModRegistry::declare (Registrar::declare_mod_registry) |
| `PermissionGatherEvent.Handler` | ✅ mod API | Registrar::register_permission_handler, selected by server.toml's [permissions] handler |
| `PermissionGatherEvent.Nodes` | ✅ mod API | Registrar::register_permission_node |
| `RegisterBlockModelsEvent` | ✅ mod API | register_model_loaders (a model's loader, with bake_model_loader) and register_block_state_models (a blockstate's definition type) |
| `RegisterCapabilitiesEvent` | ✅ mod API | Registrar::block_capability, Registrar::block_entity_capability |
| `RegisterCauldronInteractionEvent.Dispatcher` | ✅ mod API | register_cauldron_interaction's CauldronInteractions::register (the block is the dispatcher) |
| `RegisterClientPayloadHandlersEvent` | ✅ mod API | payload_handlers (a payload's client handler) |
| `RegisterConfigurationTasksEvent` | ✅ mod API | Registrar::register_configuration_task |
| `RegisterGameRuleCategoryEvent` | ✅ mod API | Registrar::game_rule_category |
| `RegisterItemDecorationsEvent` | ✅ mod API | ItemPart::item_decorations (an item's part is its decorator) |
| `RegisterKeyMappingsEvent` | ✅ mod API | Registrar::register_key_mapping |
| `RegisterPayloadHandlersEvent` | ✅ mod API | Registrar::payload_handlers |
| `RegisterRpcSchemaEvent` | ✅ mod API | Registrar::rpc_method (a method under the mod's namespace with its schema and an RpcMethodHandler; the management server dispatches to it and lists it in rpc.discover) |
| `RegisterSpawnPlacementsEvent` | ✅ mod API | Registrar::declare_spawn_placement |
| `RegisterTicketControllersEvent` | ✅ mod API | Registrar::register_ticket_controller |
| `RegisterTooltipAppendersEvent` | ✅ mod API | Registrar::register_tooltip_appender (a component's lines and their placement) |
| `AddDebugSubscriptionFlagsEvent` | — not needed | adds flags for the server-to-client debug data streams of vanilla's debug views; Horizon has no such subscription channel, a mod's debug renderer is client-side (register_debug_renderers) and a mod sends server data with its own payload |
| `FrameGraphSetupEvent` | — not needed | adds passes and resources to the frame graph vanilla's Blaze3D renderer builds each frame; Horizon's wgpu renderer has no frame graph a mod could add nodes to, a mod's own draw is a register_render_pipelines pipeline or a render-level stage hook |
| `GatherDataEvent.Client` | — not needed | data generation runs at development time, not in the game |
| `GatherDataEvent.Server` | — not needed | data generation runs at development time, not in the game |
| `GatherDataRegistryEntriesEvent` | — not needed | data generation runs at development time, not in the game |
| `PrepareRenderBuffersEvent` | — not needed | lets a mod prepare its render buffers before the frame draws; Horizon has no shared buffer source (see RegisterRenderBuffersEvent), a pipeline of register_render_pipelines owns the buffers it draws from |
| `RegisterGameRuleEntryFactoryEvent` | — not needed | maps a custom game rule type to an editing widget; Horizon's rules are only the boolean and integer kinds (game_rule_bool, game_rule_int), which its game rules screen already shows as a toggle and a number field, so no custom type or widget exists |
| `RegisterLootContextParamsEvent` | — not needed | registers the parameter sets a loot table is validated against; Horizon's loot tables run with the parameters the game supplies for each loot type, and a mod changes drops with loot modifiers, not new parameter sets |
| `RegisterPipelineModifiersEvent` | — not needed | edits the shader and state of a vanilla render pipeline object; Horizon's renderer has no vanilla pipeline objects to modify, a mod draws with its own pipeline from register_render_pipelines, and a resource pack or shader pack replaces the look of vanilla drawing |
| `RegisterStructureConversionsEvent` | — not needed | adds Java-side fixers for old structure template data; Horizon upgrades structure files with its own datafixers, and a mod ships templates in the current data version |
