//! Concrete authoring extracted verbatim from the vocabulary layer.
use super::*;

/// Fixtures that tests of other crates use to install Parts.
#[cfg(any(test, feature = "testing"))]
pub mod tests {
    #[cfg(test)]
    use super::*;
    #[cfg(test)]
    use crate::*;

    /// A condition type and a surface rule register through the `Registrar`; a foreign
    /// namespace, a duplicate, a bad settings id and a rule that is not JSON refuse the mod.
    #[test]
    pub(crate) fn condition_types_and_surface_rules_register_and_refuse_bad_ones() {
        struct Never;
        impl mod_api::MaterialConditionType for Never {
            fn matches(&self, _: &mut dyn mod_api::MaterialContext) -> bool {
                false
            }
        }
        struct Valid;
        #[mod_api::__subscriptions]
        impl Hooks for Valid {
            fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
                r.register_material_condition_type("lava_lake", Never);
                r.add_surface_rule("minecraft:overworld", r#"{"type":"minecraft:block"}"#, 5);
                r.add_surface_rule("minecraft:nether", "\"test:rule\"", 0);
            }
        }
        crate::parts::tests::install_parts_fixture(&[ModEntry::new("test", Box::new(Valid))])
            .unwrap();
        let types = crate::__private::material_condition_type_declarations();
        assert_eq!(types.len(), 1);
        assert_eq!(types[0].0, "test:lava_lake");
        let rules = crate::__private::surface_rule_declarations();
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0].0, "minecraft:overworld");
        assert_eq!(rules[0].2, 5);

        struct Invalid;
        #[mod_api::__subscriptions]
        impl Hooks for Invalid {
            fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
                r.register_material_condition_type("lava_lake", Never);
                r.register_material_condition_type("lava_lake", Never);
                r.register_material_condition_type("other:lava_lake", Never);
                r.add_surface_rule("Not A Settings", "{}", 0);
                r.add_surface_rule("minecraft:overworld", "[1]", 0);
            }
        }
        let errors = install_parts(
            &[ModEntry::new("test", Box::new(Invalid))],
            &crate::parts::tests::rule_schema(),
            |_| false,
        )
        .unwrap_err();
        assert_eq!(errors.len(), 4);
        assert!(errors[0].contains("registered material condition type test:lava_lake twice"));
        assert!(errors[1].contains("namespace"));
        assert!(errors[2].contains("invalid noise settings id"));
        assert!(errors[3].contains("surface rule"));
    }
}

impl SurfaceRulesRegistrar for PartRegistrar {
    fn add_material_condition_type(
        &mut self,
        name: &str,
        ty: Arc<dyn crate::MaterialConditionType>,
    ) {
        if let Some(id) = self.owned_unique_type_id("material condition type", name, |me, id| {
            me.material_condition_types.iter().any(|t| *t.id == *id)
        }) {
            self.material_condition_types
                .push(MaterialConditionTypeInfo { id: id.into(), ty });
        }
    }
    fn add_surface_rule_json(&mut self, noise_settings: &str, rule: &str, priority: i32) {
        let Ok(settings) = crate::Identifier::parse(noise_settings) else {
            self.refused.push(format!(
                "{} added a surface rule to invalid noise settings id {noise_settings:?}",
                self.mod_id
            ));
            return;
        };
        match serde_json::from_str::<serde_json::Value>(rule) {
            Ok(serde_json::Value::Object(_) | serde_json::Value::String(_)) => {
                self.surface_rules.push(SurfaceRuleInfo {
                    noise_settings: settings.to_string().into(),
                    rule: rule.into(),
                    priority,
                });
            }
            _ => self.refused.push(format!(
                "{} added a surface rule to {settings} that is not a JSON object or string",
                self.mod_id
            )),
        }
    }
}
