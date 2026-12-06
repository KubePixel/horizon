//! Concrete authoring extracted verbatim from the vocabulary layer.
use super::*;

/// Fixtures that tests of other crates use to install Parts.
#[cfg(any(test, feature = "testing"))]
pub mod tests {
    #[cfg(test)]
    use super::*;
    #[cfg(test)]
    use crate::*;

    /// A feature registers through the `Registrar`; a foreign namespace, a duplicate and an
    /// empty name refuse the mod.
    #[test]
    pub(crate) fn features_register_and_refuse_foreign_and_duplicate_names() {
        struct Nothing;
        impl mod_api::Feature for Nothing {
            fn place(&self, _: &mut dyn mod_api::FeaturePlaceContext) -> bool {
                false
            }
        }
        struct Valid;
        #[mod_api::__subscriptions]
        impl Hooks for Valid {
            fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
                r.register_feature("lantern", Nothing);
            }
        }
        crate::parts::tests::install_parts_fixture(&[ModEntry::new("test", Box::new(Valid))])
            .unwrap();
        let features = crate::__private::feature_type_declarations();
        assert_eq!(features.len(), 1);
        assert_eq!(features[0].0, "test:lantern");

        struct Invalid;
        #[mod_api::__subscriptions]
        impl Hooks for Invalid {
            fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
                r.register_feature("lantern", Nothing);
                r.register_feature("lantern", Nothing);
                r.register_feature("other:lantern", Nothing);
                r.register_feature("", Nothing);
            }
        }
        let errors = install_parts(
            &[ModEntry::new("test", Box::new(Invalid))],
            &crate::parts::tests::rule_schema(),
            |_| false,
        )
        .unwrap_err();
        assert_eq!(errors.len(), 3);
        assert!(errors[0].contains("registered feature type test:lantern twice"));
        assert!(errors[1].contains("namespace"));
        assert!(errors[2].contains("invalid identifier \"test:\""));
    }
}

impl FeaturesRegistrar for PartRegistrar {
    fn add_feature(&mut self, name: &str, ty: Arc<dyn crate::Feature>) {
        if let Some(id) = self.owned_unique_type_id("feature type", name, |me, id| {
            me.feature_types.iter().any(|t| *t.id == *id)
        }) {
            self.feature_types
                .push(FeatureTypeInfo { id: id.into(), ty });
        }
    }
}
