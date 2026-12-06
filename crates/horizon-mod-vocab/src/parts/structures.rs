use super::*;
/// The structure types registered at startup, for the executable to hand to
/// the engine's `StructureRegistry`.
pub(crate) fn installed_structure_type_list()
-> &'static [crate::world::structure_type::StructureTypeInfo] {
    installed().map_or(&[], |installed| installed.structure_types.as_slice())
}

impl dyn Registrar + '_ {
    /// Register structure type `name` (`tower` or `mymod:tower`), the way
    /// NeoForge's registries `STRUCTURE_TYPE` and `STRUCTURE_PIECE` register
    /// once at startup: a data pack structure with `"type": "modid:tower"`
    /// then generates by `ty`'s code — its own start and pieces, placed by the
    /// game's own spacing, biome and terrain-adaptation checks. The type's id
    /// is in a namespace owned by the calling mod's manifest (`mymod:tower`); another mod's
    /// namespace, an empty name and an id registered twice refuse the mods at
    /// startup, naming the mod. `ty`'s `load_piece` is its saved pieces'
    /// loader: keep the type for as long as the game runs.
    pub fn register_structure_type<T: crate::StructureType>(&mut self, name: &str, ty: T) {
        self.add_structure_type(name, Arc::new(ty));
    }
}

/// Registrar operations for structures.
pub trait StructuresRegistrar {
    /// Register structure type `name` with `ty`; mods reach it through
    /// `register_structure_type`.
    ///
    /// On WebAssembly, worker calls run under the linked group's store lock and call budget.
    fn add_structure_type(&mut self, name: &str, ty: Arc<dyn crate::StructureType>);
    /// Register structure processor type `name` with `ty`; mods reach it through
    /// `register_structure_processor`.
    ///
    /// On WebAssembly, worker calls run under the linked group's store lock and call budget.
    fn add_structure_processor(&mut self, name: &str, ty: Arc<dyn crate::StructureProcessor>);
    /// Register structure placement type `name` with `ty`; mods reach it through
    /// `register_structure_placement_type`.
    ///
    /// On WebAssembly, worker calls run under the linked group's store lock and call budget.
    fn add_structure_placement_type(
        &mut self,
        name: &str,
        ty: Arc<dyn crate::StructurePlacementType>,
    );
    /// Switch off structure set `id`; mods reach it through `disable_structure_set`.
    fn add_disabled_structure_set(&mut self, id: &str);
}

/// The processor types registered at startup, for the executable to hand to the engine.
pub(crate) fn installed_structure_processor_list()
-> &'static [crate::world::structure_rules::ProcessorTypeInfo] {
    installed().map_or(&[], |installed| installed.structure_processors.as_slice())
}

/// The placement types registered at startup, for the executable to hand to the engine.
pub(crate) fn installed_structure_placement_list()
-> &'static [crate::world::structure_rules::PlacementTypeInfo] {
    installed().map_or(&[], |installed| installed.structure_placements.as_slice())
}

/// The structure sets the mods switched off at startup.
pub(crate) fn installed_disabled_structure_sets() -> &'static [String] {
    installed().map_or(&[], |installed| installed.disabled_structure_sets.as_slice())
}

impl dyn Registrar + '_ {
    /// Register structure processor type `name` (`thing` or `mymod:thing`), as
    /// NeoForge's registry `STRUCTURE_PROCESSOR` registers a `StructureProcessorType`
    /// once at startup: a processor list entry with `"processor_type": "modid:thing"`
    /// then runs `processor`'s code on every block, and every saved entity, of each
    /// template it is applied to. The entry's own JSON is the processor's
    /// [`config`](crate::ProcessSettings::config). The id is in a namespace owned by the
    /// calling mod's manifest; another mod's namespace, an empty name and an id
    /// registered twice refuse the mods at startup, naming the mod.
    pub fn register_structure_processor<P: crate::StructureProcessor>(
        &mut self,
        name: &str,
        processor: P,
    ) {
        self.add_structure_processor(name, Arc::new(processor));
    }

    /// Register structure placement type `name` (`ring` or `mymod:ring`), as NeoForge's
    /// registry `STRUCTURE_PLACEMENT` registers a `StructurePlacementType` once at
    /// startup: a structure set with `"placement": {"type": "modid:ring"}` then starts
    /// where `placement`'s [`is_placement_chunk`](crate::StructurePlacementType::is_placement_chunk)
    /// says, still under the set's own `frequency` and exclusion zone. Ids are checked as
    /// for [`register_structure_processor`](Self::register_structure_processor).
    /// `minecraft:random_spread` (with `horizon:ring_sections`) and the other vanilla
    /// types stay the game's.
    pub fn register_structure_placement_type<P: crate::StructurePlacementType>(
        &mut self,
        name: &str,
        placement: P,
    ) {
        self.add_structure_placement_type(name, Arc::new(placement));
    }

    /// Switch off structure set `id` (`minecraft:strongholds`, `minecraft:mineshafts`),
    /// the way a NeoForge mod removes one with a `neoforge:remove` biome-modifier-style
    /// data pack entry: the set is not decoded, so it never starts a structure and a
    /// locate never finds it. Any namespace may be named, since the point is to switch
    /// off another pack's set; naming a set that does not exist is not an error (it may
    /// belong to an optional mod). An invalid id refuses the mod at startup.
    pub fn disable_structure_set(&mut self, id: &str) {
        self.add_disabled_structure_set(id);
    }
}
