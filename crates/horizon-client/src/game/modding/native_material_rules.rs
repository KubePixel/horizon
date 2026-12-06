//! The engine side of the material condition types a mod registers
//! (`Registrar::register_material_condition_type`): a mod's condition as the surface builder
//! tests it on the worldgen workers, and the surface rules mods added to noise settings.
//! `mod_api` keeps only the API's traits.
use horizon_core::nbt::Tag;
use horizon_world::worldgen::{
    mod_material::{
        AddedSurfaceRule, ModMaterialConditionType, ModMaterialConditionTypes, ModMaterialContext,
    },
    structure::processor::ProcessorRandom,
};
use mod_api::{MaterialConditionType, MaterialContext, StructureRandom};
use std::sync::Arc;

/// A mod's condition, as a material rule tests it.
struct ConditionAdapter {
    id: String,
    inner: Arc<dyn MaterialConditionType>,
}

/// A random of the surface, as a mod draws from it.
struct Drawn(Box<dyn ProcessorRandom>);
impl StructureRandom for Drawn {
    fn next_int_bound(&mut self, bound: i32) -> i32 {
        self.0.int(bound)
    }
    fn next_long(&mut self) -> i64 {
        self.0.long()
    }
    fn next_float(&mut self) -> f32 {
        self.0.float()
    }
    fn next_double(&mut self) -> f64 {
        self.0.double()
    }
    fn next_boolean(&mut self) -> bool {
        self.0.boolean()
    }
}

/// The engine's block context, as a [`MaterialContext`].
struct View<'a> {
    context: &'a mut dyn ModMaterialContext,
    config: &'a Arc<Tag>,
    drawn: Option<Drawn>,
}

impl MaterialContext for View<'_> {
    fn config(&self) -> Arc<Tag> {
        self.config.clone()
    }
    fn block_pos(&self) -> [i32; 3] {
        self.context.block_pos()
    }
    fn stone_depth_above(&self) -> i32 {
        self.context.stone_depth_above()
    }
    fn stone_depth_below(&self) -> i32 {
        self.context.stone_depth_below()
    }
    fn surface_depth(&self) -> i32 {
        self.context.surface_depth()
    }
    fn water_height(&self) -> i32 {
        self.context.water_height()
    }
    fn biome(&mut self) -> Option<String> {
        self.context.biome().map(|biome| biome.to_string())
    }
    fn noise(&mut self, name: &str) -> Option<f64> {
        self.context.noise(name)
    }
    fn positional_random(&mut self, name: &str) -> &mut dyn StructureRandom {
        let random = Drawn(self.context.positional_random(name));
        self.drawn.insert(random)
    }
}

impl ModMaterialConditionType for ConditionAdapter {
    fn prepare_config(&self, config: &serde_json::Value) -> Result<Arc<Tag>, String> {
        super::native_structure_rules::convert_config(&self.id, config)
    }
    fn matches(&self, config: &Arc<Tag>, context: &mut dyn ModMaterialContext) -> bool {
        self.inner.matches(&mut View {
            context,
            config,
            drawn: None,
        })
    }
}

/// The condition types the mods registered, for the engine's material rule decoder.
pub(in crate::game) fn installed_material_condition_types() -> ModMaterialConditionTypes {
    mod_api::__private::material_condition_type_declarations()
        .into_iter()
        .map(|(id, inner)| {
            let adapter: Arc<dyn ModMaterialConditionType> = Arc::new(ConditionAdapter {
                id: id.clone(),
                inner,
            });
            (id, adapter)
        })
        .collect()
}

/// The surface rules the mods added to noise settings, for the engine's generator data.
pub(in crate::game) fn installed_surface_rules() -> Vec<AddedSurfaceRule> {
    mod_api::__private::surface_rule_declarations()
        .into_iter()
        .map(|(noise_settings, rule, priority)| AddedSurfaceRule {
            noise_settings,
            rule,
            priority,
        })
        .collect()
}
