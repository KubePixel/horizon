use super::*;

/// Registrar operations for surface rules.
pub trait SurfaceRulesRegistrar {
    /// Register material condition type `name` with `ty`; mods reach it through
    /// `register_material_condition_type`.
    ///
    /// On WebAssembly, worker calls run under the linked group's store lock and call budget.
    fn add_material_condition_type(
        &mut self,
        name: &str,
        ty: Arc<dyn crate::MaterialConditionType>,
    );
    /// Append `rule` (material rule JSON) to the surface rule of noise settings `noise_settings`;
    /// mods reach it through `add_surface_rule`.
    fn add_surface_rule_json(&mut self, noise_settings: &str, rule: &str, priority: i32);
}

/// The condition types registered at startup, for the executable to hand to the engine.
pub(crate) fn installed_material_condition_type_list()
-> &'static [crate::world::surface_rules::MaterialConditionTypeInfo] {
    installed().map_or(&[], |installed| {
        installed.material_condition_types.as_slice()
    })
}

/// The surface rules the mods added, for the executable to hand to the engine.
pub(crate) fn installed_surface_rule_list()
-> &'static [crate::world::surface_rules::SurfaceRuleInfo] {
    installed().map_or(&[], |installed| installed.surface_rules.as_slice())
}

impl dyn Registrar + '_ {
    /// Register material condition type `name` (`lava_lake` or `mymod:lava_lake`), the 26.3
    /// form of NeoForge's registry `MATERIAL_CONDITION` (1.21's `SurfaceRules.ConditionSource`
    /// codecs): a surface rule's `if_true` with `{"type": "modid:lava_lake", ...}` then asks
    /// `condition`'s [`matches`](crate::MaterialConditionType::matches) for each block, with the
    /// object itself as [`config`](crate::MaterialContext::config). The id is in a namespace
    /// owned by the calling mod's manifest; another mod's namespace, an empty name and an id
    /// registered twice refuse the mods at startup, naming the mod.
    pub fn register_material_condition_type<T: crate::MaterialConditionType>(
        &mut self,
        name: &str,
        condition: T,
    ) {
        self.add_material_condition_type(name, Arc::new(condition));
    }

    /// Append `rule`, a material rule as JSON (`{"type": "minecraft:condition", ...}`, a
    /// `sequence`, a `block`, or the id of a rule in the `worldgen/material_rule` registry), to
    /// the surface rule of noise settings `noise_settings` (`minecraft:overworld`), as
    /// Lithostitched's `add_surface_rule` and Regions Unexplored do to the Overworld's. The
    /// settings then try the added rules before their own, the higher `priority` first and
    /// registration order among equals, so a rule that matches wins over the vanilla surface.
    /// Naming settings that do not exist (an optional mod's) is not an error; an invalid
    /// settings id, or `rule` that is not a JSON object or string, refuses the mod at startup.
    pub fn add_surface_rule(&mut self, noise_settings: &str, rule: &str, priority: i32) {
        self.add_surface_rule_json(noise_settings, rule, priority);
    }
}
