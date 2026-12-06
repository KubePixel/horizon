//! Concrete authoring extracted verbatim from the vocabulary layer.
use super::*;

/// Fixtures that tests of other crates use to install Parts.
#[cfg(any(test, feature = "testing"))]
pub mod tests {
    #[cfg(test)]
    use super::*;
    #[cfg(test)]
    use crate::*;

    /// A structure type twice, one in an unowned namespace and one without
    /// a name: every registration is refused at startup, naming the mod.
    #[test]
    pub(crate) fn duplicate_and_foreign_structure_types_refuse_registration() {
        struct Tower;
        impl mod_api::StructureType for Tower {
            fn find_generation_point(
                &self,
                _: &mut dyn mod_api::GenerationContext,
            ) -> Option<mod_api::FoundStructure> {
                None
            }
            fn load_piece(
                &self,
                _: &dyn mod_api::BlockMetadata,
                _: &mod_api::Compound,
            ) -> Result<std::sync::Arc<dyn mod_api::StructurePiece>, mod_api::StructureError>
            {
                Err(mod_api::StructureError("fixture has no pieces".into()))
            }
        }
        struct Valid;
        #[mod_api::__subscriptions]
        impl Hooks for Valid {
            fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
                r.register_structure_type("tower", Tower);
            }
        }
        crate::parts::tests::install_parts_fixture(&[ModEntry::new("test", Box::new(Valid))])
            .unwrap();
        let types = crate::__private::structure_type_declarations();
        assert!(types.iter().any(|(id, _)| id == "test:tower"));
        assert_eq!(types.len(), 1);

        struct Invalid;
        #[mod_api::__subscriptions]
        impl Hooks for Invalid {
            fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
                r.register_structure_type("tower", Tower);
                r.register_structure_type("tower", Tower);
                r.register_structure_type("other:tower", Tower);
                r.register_structure_type("", Tower);
            }
        }
        let errors = install_parts(
            &[ModEntry::new("test", Box::new(Invalid))],
            &crate::parts::tests::rule_schema(),
            |_| false,
        )
        .unwrap_err();
        assert_eq!(errors.len(), 3);
        assert!(errors[0].contains("test registered structure type test:tower twice"));
        assert!(errors[1].contains("namespace"));
        assert!(errors[2].contains("invalid identifier \"test:\""));
    }

    /// A processor, a placement type and a disabled set register through the `Registrar`;
    /// a foreign namespace, a duplicate and an invalid set id refuse the mod.
    #[test]
    pub(crate) fn processor_and_placement_types_and_disabled_sets_register() {
        struct Nothing;
        impl mod_api::StructureProcessor for Nothing {
            fn process_block(
                &self,
                _: &mut dyn mod_api::ProcessorLevel,
                block: mod_api::ProcessedBlock,
                _: &mod_api::ProcessSettings,
            ) -> Option<mod_api::ProcessedBlock> {
                Some(block)
            }
        }
        impl mod_api::StructurePlacementType for Nothing {
            fn is_placement_chunk(
                &self,
                _: &mut dyn mod_api::StructurePlacementContext,
                _: mod_api::ChunkPos,
            ) -> bool {
                false
            }
        }
        struct Valid;
        #[mod_api::__subscriptions]
        impl Hooks for Valid {
            fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
                r.register_structure_processor("pick", Nothing);
                r.register_structure_placement_type("ring", Nothing);
                r.disable_structure_set("minecraft:strongholds");
                r.disable_structure_set("minecraft:strongholds");
            }
        }
        crate::parts::tests::install_parts_fixture(&[ModEntry::new("test", Box::new(Valid))])
            .unwrap();
        let processors = crate::__private::structure_processor_declarations();
        assert_eq!(processors.len(), 1);
        assert_eq!(processors[0].0, "test:pick");
        assert_eq!(
            crate::__private::structure_placement_declarations()[0].0,
            "test:ring"
        );
        assert_eq!(
            crate::__private::disabled_structure_sets(),
            ["minecraft:strongholds"]
        );

        struct Invalid;
        #[mod_api::__subscriptions]
        impl Hooks for Invalid {
            fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
                r.register_structure_processor("pick", Nothing);
                r.register_structure_processor("pick", Nothing);
                r.register_structure_placement_type("other:ring", Nothing);
                r.disable_structure_set("Not A Set");
            }
        }
        let errors = install_parts(
            &[ModEntry::new("test", Box::new(Invalid))],
            &crate::parts::tests::rule_schema(),
            |_| false,
        )
        .unwrap_err();
        assert_eq!(errors.len(), 3);
        assert!(errors[0].contains("registered structure processor type test:pick twice"));
        assert!(errors[1].contains("namespace"));
        assert!(errors[2].contains("invalid structure set id"));
    }
}

impl StructuresRegistrar for PartRegistrar {
    fn add_structure_type(&mut self, name: &str, ty: Arc<dyn crate::StructureType>) {
        let id = match self.owned_declaration_id(name) {
            Ok(id) => id,
            Err(reason) => {
                self.refused.push(reason);
                return;
            }
        };
        let refusal = {
            self.structure_types
                .iter()
                .any(|t| *t.id == *id)
                .then(|| format!("{} registered structure type {id} twice", self.mod_id))
        };
        if let Some(refusal) = refusal {
            self.refused.push(refusal);
            return;
        }
        self.structure_types
            .push(StructureTypeInfo { id: id.into(), ty });
    }
    fn add_structure_processor(&mut self, name: &str, ty: Arc<dyn crate::StructureProcessor>) {
        if let Some(id) = self.owned_unique_type_id("structure processor type", name, |me, id| {
            me.structure_processors.iter().any(|t| *t.id == *id)
        }) {
            self.structure_processors
                .push(ProcessorTypeInfo { id: id.into(), ty });
        }
    }
    fn add_structure_placement_type(
        &mut self,
        name: &str,
        ty: Arc<dyn crate::StructurePlacementType>,
    ) {
        if let Some(id) = self.owned_unique_type_id("structure placement type", name, |me, id| {
            me.structure_placements.iter().any(|t| *t.id == *id)
        }) {
            self.structure_placements
                .push(PlacementTypeInfo { id: id.into(), ty });
        }
    }
    fn add_disabled_structure_set(&mut self, id: &str) {
        match crate::Identifier::parse(id) {
            Ok(id) => {
                let id = id.to_string();
                if !self.disabled_structure_sets.contains(&id) {
                    self.disabled_structure_sets.push(id);
                }
            }
            Err(_) => self.refused.push(format!(
                "{} disabled invalid structure set id {id:?}",
                self.mod_id
            )),
        }
    }
}

impl PartRegistrar {
    /// A type id under this mod's namespace that no other `table` entry holds.
    pub(super) fn owned_unique_type_id(
        &mut self,
        kind: &str,
        name: &str,
        taken: impl Fn(&Self, &str) -> bool,
    ) -> Option<String> {
        let id = match self.owned_declaration_id(name) {
            Ok(id) => id,
            Err(reason) => {
                self.refused.push(reason);
                return None;
            }
        };
        if taken(self, &id) {
            let refusal = format!("{} registered {kind} {id} twice", self.mod_id);
            self.refused.push(refusal);
            return None;
        }
        Some(id)
    }
}
