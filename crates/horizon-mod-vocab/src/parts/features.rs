use super::*;

/// Registrar operations for worldgen features.
pub trait FeaturesRegistrar {
    /// Register feature type `name` with `ty`; mods reach it through `register_feature`.
    ///
    /// On WebAssembly, worker calls run under the linked group's store lock and call budget.
    fn add_feature(&mut self, name: &str, ty: Arc<dyn crate::Feature>);
}

/// The feature types registered at startup, for the executable to hand to the engine.
pub(crate) fn installed_feature_type_list()
-> &'static [crate::world::feature_rules::FeatureTypeInfo] {
    installed().map_or(&[], |installed| installed.feature_types.as_slice())
}

impl dyn Registrar + '_ {
    /// Register feature type `name` (`lantern` or `mymod:lantern`), as NeoForge's registry
    /// `FEATURE` registers a `Feature` subclass once at startup: a configured feature with
    /// `"type": "modid:lantern"` then runs `feature`'s
    /// [`place`](crate::Feature::place) wherever a placed feature, a biome, a feature
    /// `sequence`, a template pool's feature element or a bone meal names it, with the
    /// configured feature's `config` object as
    /// [`config`](crate::FeaturePlaceContext::config). The id is in a namespace owned by the
    /// calling mod's manifest; another mod's namespace, an empty name and an id registered
    /// twice refuse the mods at startup, naming the mod. Keep the type for as long as the
    /// game runs.
    pub fn register_feature<F: crate::Feature>(&mut self, name: &str, feature: F) {
        self.add_feature(name, Arc::new(feature));
    }
}
