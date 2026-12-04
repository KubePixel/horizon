#![cfg(test)]
//! Behaviour tests of the NeoForge coverage package `networking-and-registries`: a native test
//! mod answers a client registration hook (or a server-side one), the engine's own start-up
//! code keeps the answer, and the test reads what the engine now holds. Registrations are
//! process globals, so each test runs in its own process; each first starts as a dedicated
//! server (which registers nothing) and then as a client.
use crate::game::execution_role::ExecutionRole;
use mod_api::RegistrationContext;
use std::sync::Arc;

/// Installs `hooks` as the one mod `probe`, as the game's start-up does.
fn install(hooks: impl mod_api::Hooks + 'static) {
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("probe", Box::new(hooks))].into();
    mod_platform::__private::install(mods.clone());
    crate::game::api_values::install_parts(&mods).unwrap();
}

const PREFIX: &str = "game::neoforge_coverage_network_tests::";

#[test]
fn a_native_face_hider_is_kept_for_the_mesher_only_on_a_client() {
    crate::game::in_own_process(
        &format!("{PREFIX}a_native_face_hider_is_kept_for_the_mesher_only_on_a_client"),
        || {
            struct Hider;
            impl mod_api::FaceHider for Hider {
                fn hides_neighbor_face(
                    &self,
                    _: &dyn mod_api::BlockAndTintGetter,
                    _: [i32; 3],
                    _: &mod_api::BlockState,
                    _: &mod_api::BlockState,
                    _: mod_api::Direction,
                ) -> bool {
                    true
                }
            }
            struct Probe;
            #[mod_api::__subscriptions]
            impl mod_api::Hooks for Probe {
                fn register_face_hiders(
                    &self,
                    _: &RegistrationContext,
                    event: &mut mod_api::RegisterFaceHidersEvent<'_>,
                ) {
                    event
                        .hiders
                        .register(vec!["probe:glass".into()], Arc::new(Hider));
                }
            }
            install(Probe);
            crate::game::mods::register_model_properties(ExecutionRole::DedicatedServer);
            assert!(!horizon_client::mesher::face_hiding::has_native_hiders());
            crate::game::mods::register_model_properties(ExecutionRole::Client);
            assert!(horizon_client::mesher::face_hiding::has_native_hiders());
        },
    );
}

#[test]
fn a_face_hiding_rule_is_kept_as_the_meshers_table_only_on_a_client() {
    crate::game::in_own_process(
        &format!("{PREFIX}a_face_hiding_rule_is_kept_as_the_meshers_table_only_on_a_client"),
        || {
            struct Probe;
            #[mod_api::__subscriptions]
            impl mod_api::Hooks for Probe {
                fn register_face_hiding(
                    &self,
                    _: &RegistrationContext,
                    event: &mut mod_api::RegisterFaceHidingEvent<'_>,
                ) {
                    event.rules.push(mod_api::FaceHidingRule {
                        block: "probe:glass".into(),
                        hides: vec!["probe:glass".into()],
                        sides: 0b11_0000,
                        accepts_external: false,
                    });
                }
            }
            install(Probe);
            crate::game::mods::register_model_properties(ExecutionRole::DedicatedServer);
            assert!(horizon_client::mesher::face_hiding::installed_rules().is_empty());
            crate::game::mods::register_model_properties(ExecutionRole::Client);
            let rules = horizon_client::mesher::face_hiding::installed_rules();
            assert_eq!(rules.len(), 1);
            assert_eq!(rules[0].block, "probe:glass");
            assert_eq!(rules[0].hides, ["probe:glass"]);
            assert_eq!(rules[0].sides, 0b11_0000);
            assert!(!rules[0].accepts_external);
        },
    );
}

#[test]
fn a_native_model_selector_is_kept_for_its_block_only_on_a_client() {
    crate::game::in_own_process(
        &format!("{PREFIX}a_native_model_selector_is_kept_for_its_block_only_on_a_client"),
        || {
            struct Selector;
            impl mod_api::ModelSelector for Selector {
                fn select(&self, _: &str, _: &[mod_api::ModelEntry]) -> Vec<String> {
                    vec!["probe:pipe_arm".into()]
                }
            }
            struct Probe;
            #[mod_api::__subscriptions]
            impl mod_api::Hooks for Probe {
                fn register_model_selectors(
                    &self,
                    _: &RegistrationContext,
                    event: &mut mod_api::RegisterModelSelectorsEvent<'_>,
                ) {
                    event
                        .selectors
                        .register(vec!["probe:pipe".into()], Arc::new(Selector));
                }
            }
            install(Probe);
            crate::game::mods::register_model_properties(ExecutionRole::DedicatedServer);
            assert!(horizon_client::model_data::data_models().1.is_none());
            crate::game::mods::register_model_properties(ExecutionRole::Client);
            let selectors = horizon_client::model_data::data_models().1.unwrap();
            assert_eq!(selectors.keys().collect::<Vec<_>>(), ["probe:pipe"]);
        },
    );
}

#[test]
fn a_mod_colour_resolver_is_kept_for_the_mesher_only_on_a_client() {
    crate::game::in_own_process(
        &format!("{PREFIX}a_mod_colour_resolver_is_kept_for_the_mesher_only_on_a_client"),
        || {
            struct Frost;
            impl mod_api::BiomeColorResolver for Frost {
                fn color(&self, _: &str, _: &mod_api::ResolverBiome, _: f64, _: f64) -> u32 {
                    0xE0F0FF
                }
            }
            struct Probe;
            #[mod_api::__subscriptions]
            impl mod_api::Hooks for Probe {
                fn register_color_resolvers(
                    &self,
                    _: &RegistrationContext,
                    event: &mut mod_api::RegisterColorResolversEvent<'_>,
                ) {
                    event.resolvers.register(Arc::new(Frost));
                }
            }
            install(Probe);
            crate::game::mods::register_meshing(ExecutionRole::DedicatedServer);
            assert_eq!(horizon_client::mesher::registered_color_resolver_count(), 0);
            crate::game::mods::register_meshing(ExecutionRole::Client);
            assert_eq!(horizon_client::mesher::registered_color_resolver_count(), 1);
        },
    );
}

#[test]
fn a_mod_block_tint_source_makes_the_mesher_ask_the_game_for_block_values_only_on_a_client() {
    crate::game::in_own_process(
        &format!(
            "{PREFIX}a_mod_block_tint_source_makes_the_mesher_ask_the_game_for_block_values_only_on_a_client"
        ),
        || {
            struct Dyed;
            impl mod_api::BlockTintSource for Dyed {
                fn color(&self, _: &mod_api::BlockState, _: &dyn mod_api::BlockMetadata) -> u32 {
                    0xFFB0_2E26
                }
            }
            struct Probe;
            #[mod_api::__subscriptions]
            impl mod_api::Hooks for Probe {
                fn register_block_tint_sources(
                    &self,
                    _: &RegistrationContext,
                    event: &mut mod_api::RegisterBlockTintSourcesEvent<'_>,
                ) {
                    event.sources.register(
                        vec![mod_api::TintLayer::Source(Arc::new(Dyed))],
                        vec!["probe:lamp".into()],
                    );
                }
            }
            install(Probe);
            crate::game::mods::register_meshing(ExecutionRole::DedicatedServer);
            assert!(!horizon_client::mesher::has_custom_block_tint_sources());
            crate::game::mods::register_meshing(ExecutionRole::Client);
            assert!(horizon_client::mesher::has_custom_block_tint_sources());
        },
    );
}

#[test]
fn a_particle_group_is_kept_in_order_and_one_in_vanillas_namespace_is_left_out() {
    crate::game::in_own_process(
        &format!("{PREFIX}a_particle_group_is_kept_in_order_and_one_in_vanillas_namespace_is_left_out"),
        || {
            struct Probe;
            #[mod_api::__subscriptions]
            impl mod_api::Hooks for Probe {
                fn register_particle_groups(
                    &self,
                    _: &RegistrationContext,
                    event: &mut mod_api::RegisterParticleGroupsEvent<'_>,
                ) {
                    for (id, particle) in [("probe:glow", "probe:orbit"), ("minecraft:mine", "probe:x")] {
                        event.groups.push(mod_api::ParticleGroup {
                            id: id.into(),
                            blend: mod_api::ParticleBlend::Translucent,
                            particles: vec![particle.into()],
                        });
                    }
                }
            }
            install(Probe);
            crate::game::mods::register_particles(ExecutionRole::DedicatedServer);
            assert!(horizon_client::particles::registered_particle_groups().is_empty());
            crate::game::mods::register_particles(ExecutionRole::Client);
            let groups = horizon_client::particles::registered_particle_groups();
            assert_eq!(groups.len(), 1);
            assert_eq!(groups[0].id, "probe:glow");
            assert_eq!(groups[0].particles, ["probe:orbit"]);
        },
    );
}

#[test]
fn a_particle_provider_is_kept_by_its_type_name_only_on_a_client() {
    crate::game::in_own_process(
        &format!("{PREFIX}a_particle_provider_is_kept_by_its_type_name_only_on_a_client"),
        || {
            struct Orbit;
            impl mod_api::ParticleProvider for Orbit {
                fn tick(&self, particle: &mut mod_api::ModParticle) {
                    particle.removed = true;
                }
            }
            struct Probe;
            #[mod_api::__subscriptions]
            impl mod_api::Hooks for Probe {
                fn register_particle_providers(
                    &self,
                    _: &RegistrationContext,
                    event: &mut mod_api::RegisterParticleProvidersEvent<'_>,
                ) {
                    event.providers.register("probe:orbit".into(), Arc::new(Orbit));
                }
            }
            install(Probe);
            crate::game::mods::register_particles(ExecutionRole::DedicatedServer);
            assert!(horizon_client::particles::registered_particle_provider_names().is_empty());
            crate::game::mods::register_particles(ExecutionRole::Client);
            assert_eq!(
                horizon_client::particles::registered_particle_provider_names(),
                ["probe:orbit"]
            );
        },
    );
}

#[test]
fn a_json_animation_target_lets_an_animation_file_name_it_and_an_unregistered_one_still_fails() {
    crate::game::in_own_process(
        &format!(
            "{PREFIX}a_json_animation_target_lets_an_animation_file_name_it_and_an_unregistered_one_still_fails"
        ),
        || {
            struct Probe;
            #[mod_api::__subscriptions]
            impl mod_api::Hooks for Probe {
                fn register_json_animation_types(
                    &self,
                    _: &RegistrationContext,
                    event: &mut mod_api::RegisterJsonAnimationTypesEvent<'_>,
                ) {
                    event.types.push(mod_api::JsonAnimationType::Target(
                        mod_api::Identifier::parse("probe:glow").unwrap(),
                    ));
                }
            }
            let file = |target: &str| {
                format!(
                    r#"{{"length":1.0,"animations":[{{"bone":"b","target":"{target}","keyframes":[
                    {{"timestamp":0.0,"target":[1,2,3],"interpolation":"minecraft:linear"}}]}}]}}"#
                )
            };
            let parse = |target: &str| {
                horizon_client_render::mod_animations::parse(
                    mod_api::Identifier::parse("probe:anim").unwrap(),
                    &file(target),
                )
            };
            install(Probe);
            crate::game::mods::register_resource_sources(ExecutionRole::DedicatedServer);
            assert!(parse("probe:glow").unwrap_err().contains("unknown target probe:glow"));
            crate::game::mods::register_resource_sources(ExecutionRole::Client);
            assert!(parse("probe:glow").is_ok());
            assert!(parse("probe:other").unwrap_err().contains("unknown target probe:other"));
        },
    );
}

#[test]
fn a_render_pipeline_is_published_in_slot_order_only_on_a_client() {
    crate::game::in_own_process(
        &format!("{PREFIX}a_render_pipeline_is_published_in_slot_order_only_on_a_client"),
        || {
            struct Probe;
            #[mod_api::__subscriptions]
            impl mod_api::Hooks for Probe {
                fn register_render_pipelines(
                    &self,
                    _: &RegistrationContext,
                    event: &mut mod_api::RegisterRenderPipelinesEvent<'_>,
                ) {
                    for name in ["probe:glow", "probe:haze"] {
                        let id = mod_api::Identifier::parse(name).unwrap();
                        event.pipelines.push(mod_api::RenderPipeline::new(
                            id.clone(),
                            id,
                            mod_api::PipelineBlend::Additive,
                            mod_api::WorldDepth::Tested,
                        ));
                    }
                }
            }
            install(Probe);
            crate::game::mods::register_render_pipelines(ExecutionRole::DedicatedServer);
            assert!(horizon_client_render::mod_pipelines::registered_pipeline_ids().is_empty());
            crate::game::mods::register_render_pipelines(ExecutionRole::Client);
            let ids: Vec<String> = horizon_client_render::mod_pipelines::registered_pipeline_ids()
                .iter()
                .map(ToString::to_string)
                .collect();
            assert_eq!(ids, ["probe:glow", "probe:haze"]);
        },
    );
}

#[test]
fn a_special_model_renderer_gives_its_type_a_slot_for_item_definitions_only_on_a_client() {
    crate::game::in_own_process(
        &format!(
            "{PREFIX}a_special_model_renderer_gives_its_type_a_slot_for_item_definitions_only_on_a_client"
        ),
        || {
            struct Skillet;
            impl mod_api::SpecialModelRenderer for Skillet {
                fn extract(
                    &self,
                    _: &dyn mod_api::ClientHost,
                    _: &mod_api::ItemStack,
                    _: &mod_api::Tag,
                ) -> Result<Vec<mod_api::SpecialModelPart>, String> {
                    Ok(vec![mod_api::SpecialModelPart::new("probe:item/skillet_pan")])
                }
            }
            struct Probe;
            #[mod_api::__subscriptions]
            impl mod_api::Hooks for Probe {
                fn register_special_model_renderer(
                    &self,
                    _: &RegistrationContext,
                    event: &mut mod_api::RegisterSpecialModelRendererEvent<'_>,
                ) {
                    event
                        .renderers
                        .register("probe:skillet".into(), Arc::new(Skillet));
                }
            }
            install(Probe);
            crate::game::mods::register_resource_sources(ExecutionRole::DedicatedServer);
            assert!(horizon_assets::item_model::special_model_slot("probe:skillet").is_none());
            crate::game::mods::register_resource_sources(ExecutionRole::Client);
            assert!(horizon_assets::item_model::special_model_slot("probe:skillet").is_some());
            assert!(horizon_assets::item_model::special_model_slot("probe:other").is_none());
        },
    );
}
