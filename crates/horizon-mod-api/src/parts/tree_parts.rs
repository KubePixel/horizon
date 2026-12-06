//! Concrete authoring extracted verbatim from the vocabulary layer.
use super::*;

/// Fixtures that tests of other crates use to install Parts.
#[cfg(any(test, feature = "testing"))]
pub mod tests {
    #[cfg(test)]
    use super::*;
    #[cfg(test)]
    use crate::*;

    /// A trunk placer, a foliage placer and a state provider register through the `Registrar`;
    /// a foreign namespace, a duplicate and an empty name refuse the mod.
    #[test]
    pub(crate) fn tree_parts_register_and_refuse_foreign_and_duplicate_names() {
        struct Nothing;
        impl mod_api::TrunkPlacerType for Nothing {
            fn place_trunk(
                &self,
                _: &mut dyn mod_api::TreeContext,
                _: i32,
                _: [i32; 3],
            ) -> Vec<mod_api::FoliageAttachment> {
                Vec::new()
            }
        }
        impl mod_api::FoliagePlacerType for Nothing {
            fn foliage_height(&self, _: &mut dyn mod_api::TreeContext, _: i32) -> i32 {
                0
            }
            fn create_foliage(
                &self,
                _: &mut dyn mod_api::TreeContext,
                _: i32,
                _: mod_api::FoliageAttachment,
                _: i32,
                _: i32,
            ) {
            }
        }
        impl mod_api::BlockStateProviderType for Nothing {
            fn state(
                &self,
                _: &mut dyn mod_api::StateProviderContext,
                _: [i32; 3],
            ) -> Option<mod_api::BlockState> {
                None
            }
        }
        struct Valid;
        #[mod_api::__subscriptions]
        impl Hooks for Valid {
            fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
                r.register_trunk_placer_type("twisted", Nothing);
                r.register_foliage_placer_type("twisted", Nothing);
                r.register_state_provider_type("twisted", Nothing);
            }
        }
        crate::parts::tests::install_parts_fixture(&[ModEntry::new("test", Box::new(Valid))])
            .unwrap();
        assert_eq!(
            crate::__private::trunk_placer_type_declarations()[0].0,
            "test:twisted"
        );
        assert_eq!(
            crate::__private::foliage_placer_type_declarations()[0].0,
            "test:twisted"
        );
        assert_eq!(
            crate::__private::state_provider_type_declarations()[0].0,
            "test:twisted"
        );

        struct Invalid;
        #[mod_api::__subscriptions]
        impl Hooks for Invalid {
            fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
                r.register_trunk_placer_type("twisted", Nothing);
                r.register_trunk_placer_type("twisted", Nothing);
                r.register_foliage_placer_type("other:twisted", Nothing);
                r.register_state_provider_type("", Nothing);
            }
        }
        let errors = install_parts(
            &[ModEntry::new("test", Box::new(Invalid))],
            &crate::parts::tests::rule_schema(),
            |_| false,
        )
        .unwrap_err();
        assert_eq!(errors.len(), 3);
        assert!(errors[0].contains("registered trunk placer type test:twisted twice"));
        assert!(errors[1].contains("namespace"));
        assert!(errors[2].contains("invalid identifier \"test:\""));
    }
}

impl TreePartsRegistrar for PartRegistrar {
    fn add_trunk_placer_type(&mut self, name: &str, ty: Arc<dyn crate::TrunkPlacerType>) {
        if let Some(id) = self.owned_unique_type_id("trunk placer type", name, |me, id| {
            me.trunk_placer_types.iter().any(|t| *t.id == *id)
        }) {
            self.trunk_placer_types
                .push(TrunkPlacerTypeInfo { id: id.into(), ty });
        }
    }
    fn add_foliage_placer_type(&mut self, name: &str, ty: Arc<dyn crate::FoliagePlacerType>) {
        if let Some(id) = self.owned_unique_type_id("foliage placer type", name, |me, id| {
            me.foliage_placer_types.iter().any(|t| *t.id == *id)
        }) {
            self.foliage_placer_types
                .push(FoliagePlacerTypeInfo { id: id.into(), ty });
        }
    }
    fn add_state_provider_type(&mut self, name: &str, ty: Arc<dyn crate::BlockStateProviderType>) {
        if let Some(id) = self.owned_unique_type_id("state provider type", name, |me, id| {
            me.state_provider_types.iter().any(|t| *t.id == *id)
        }) {
            self.state_provider_types
                .push(StateProviderTypeInfo { id: id.into(), ty });
        }
    }
}
