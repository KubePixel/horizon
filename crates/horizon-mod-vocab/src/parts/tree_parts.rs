use super::*;

/// Registrar operations for tree parts.
pub trait TreePartsRegistrar {
    /// Register trunk placer type `name` with `ty`; mods reach it through
    /// `register_trunk_placer_type`.
    ///
    /// On WebAssembly, worker calls run under the linked group's store lock and call budget.
    fn add_trunk_placer_type(&mut self, name: &str, ty: Arc<dyn crate::TrunkPlacerType>);
    /// Register foliage placer type `name` with `ty`; mods reach it through
    /// `register_foliage_placer_type`.
    ///
    /// On WebAssembly, worker calls run under the linked group's store lock and call budget.
    fn add_foliage_placer_type(&mut self, name: &str, ty: Arc<dyn crate::FoliagePlacerType>);
    /// Register block state provider type `name` with `ty`; mods reach it through
    /// `register_state_provider_type`.
    ///
    /// On WebAssembly, worker calls run under the linked group's store lock and call budget.
    fn add_state_provider_type(&mut self, name: &str, ty: Arc<dyn crate::BlockStateProviderType>);
}

/// The trunk placer types registered at startup, for the executable to hand to the engine.
pub(crate) fn installed_trunk_placer_type_list()
-> &'static [crate::world::tree_rules::TrunkPlacerTypeInfo] {
    installed().map_or(&[], |installed| installed.trunk_placer_types.as_slice())
}
/// The foliage placer types registered at startup, for the executable to hand to the engine.
pub(crate) fn installed_foliage_placer_type_list()
-> &'static [crate::world::tree_rules::FoliagePlacerTypeInfo] {
    installed().map_or(&[], |installed| installed.foliage_placer_types.as_slice())
}
/// The state provider types registered at startup, for the executable to hand to the engine.
pub(crate) fn installed_state_provider_type_list()
-> &'static [crate::world::tree_rules::StateProviderTypeInfo] {
    installed().map_or(&[], |installed| installed.state_provider_types.as_slice())
}

impl dyn Registrar + '_ {
    /// Register trunk placer type `name` (`twisted` or `mymod:twisted`), as NeoForge's
    /// registry `TRUNK_PLACER_TYPE` registers a `TrunkPlacerType` once at startup: a configured
    /// tree whose `trunk_placer` has `"type": "modid:twisted"` then places its trunk with
    /// `placer`'s [`place_trunk`](crate::TrunkPlacerType::place_trunk), under the tree's own
    /// height draws (`base_height`, `height_rand_a`, `height_rand_b`), clipping and decorators.
    /// The id is in a namespace owned by the calling mod's manifest; another mod's namespace, an
    /// empty name and an id registered twice refuse the mods at startup, naming the mod.
    pub fn register_trunk_placer_type<T: crate::TrunkPlacerType>(&mut self, name: &str, placer: T) {
        self.add_trunk_placer_type(name, Arc::new(placer));
    }

    /// Register foliage placer type `name`, as NeoForge's registry `FOLIAGE_PLACER_TYPE`
    /// registers a `FoliagePlacerType`: a tree whose `foliage_placer` has
    /// `"type": "modid:thing"` then grows its crown with `placer`, under the tree's own `radius`
    /// and `offset` providers. Ids are checked as for
    /// [`register_trunk_placer_type`](Self::register_trunk_placer_type).
    pub fn register_foliage_placer_type<T: crate::FoliagePlacerType>(
        &mut self,
        name: &str,
        placer: T,
    ) {
        self.add_foliage_placer_type(name, Arc::new(placer));
    }

    /// Register block state provider type `name`, as NeoForge's registry
    /// `BLOCK_STATE_PROVIDER_TYPE` registers a `BlockStateProviderType`: a provider with
    /// `"type": "modid:thing"` (a tree's `trunk_provider`, a `simple_block`'s `to_place`, any
    /// feature's provider) then asks `provider` for the state at each position. Ids are checked
    /// as for [`register_trunk_placer_type`](Self::register_trunk_placer_type).
    pub fn register_state_provider_type<T: crate::BlockStateProviderType>(
        &mut self,
        name: &str,
        provider: T,
    ) {
        self.add_state_provider_type(name, Arc::new(provider));
    }
}
