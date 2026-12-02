//! Validation for the registries mods declare in code and the entries they register.
use super::*;

impl ModRegistriesRegistrar for PartRegistrar {
    fn declare_mod_registry(&mut self, name: &str) -> Result<(), String> {
        let result = (|| {
            let name = owned_declaration_id(self.mod_id, name)?;
            if name.starts_with("minecraft:") {
                return Err(format!("registry {name} is in minecraft's namespace"));
            }
            if self.datapack_registries.iter().any(|d| d.key == name)
                || self.parts.mod_registries.iter().any(|t| t.name == name)
            {
                return Err(format!("registry {name} is declared twice"));
            }
            self.parts.mod_registries.push(ModRegistryTable {
                name,
                owner: self.mod_id,
                entries: Vec::new(),
            });
            Ok(())
        })();
        result.map_err(|reason| {
            self.refuse(format!(
                "mod {} mod registry {name:?}: {reason}",
                self.mod_id
            ))
        })
    }

    fn register_mod_registry_entry(&mut self, registry: &str, id: &str) -> Result<u32, String> {
        let result = (|| {
            let id = owned_declaration_id(self.mod_id, id)?;
            let mod_id = self.mod_id;
            let table = self
                .parts
                .mod_registries
                .iter_mut()
                .find(|t| t.name == registry)
                .ok_or_else(|| format!("no mod declared registry {registry} (yet)"))?;
            if let Some((owner, _)) = table.entries.iter().find(|(_, entry)| *entry == id) {
                return Err(format!("{id} is registered already, by {owner}"));
            }
            table.entries.push((mod_id, id));
            Ok((table.entries.len() - 1) as u32)
        })();
        result.map_err(|reason| {
            self.refuse(format!(
                "mod {} entry {id:?} of mod registry {registry}: {reason}",
                self.mod_id
            ))
        })
    }

    fn add_registry_alias(&mut self, registry: &str, old: &str, new: &str) -> Result<(), String> {
        let result = self.check_alias(registry, old, new);
        match result {
            Ok(new) => {
                self.parts.registry_aliases.push(RegistryAlias {
                    owner: self.mod_id,
                    registry: registry.to_owned(),
                    old: old.to_owned(),
                    new,
                });
                Ok(())
            }
            Err(reason) => Err(self.refuse(format!(
                "mod {} alias {old:?} in {registry}: {reason}",
                self.mod_id
            ))),
        }
    }
}

/// The registries aliases may name besides the mods' own.
const ALIASED: [&str; 4] = [
    "minecraft:block",
    "minecraft:item",
    "minecraft:entity_type",
    "minecraft:block_entity_type",
];

impl PartRegistrar {
    /// The alias rows of `add_registry_alias`, checked against what is known at registration.
    fn check_alias(&self, registry: &str, old: &str, new: &str) -> Result<String, String> {
        if !ALIASED.contains(&registry)
            && !self.parts.mod_registries.iter().any(|t| t.name == registry)
        {
            return Err(format!("{registry} is no aliasable registry"));
        }
        let new = owned_declaration_id(self.mod_id, new)?;
        if !namespaced(old) || old == new {
            return Err(format!("{old} is not an id other than {new}"));
        }
        if self
            .parts
            .registry_aliases
            .iter()
            .any(|a| a.registry == registry && a.old == old)
        {
            return Err(format!("{old} is aliased already"));
        }
        Ok(new)
    }
    /// Records `message` as a refusal of the mods and gives it back as the error.
    fn refuse(&mut self, message: String) -> String {
        self.refused.push(message.clone());
        message
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_library_declares_and_dependents_register_by_slot() {
        let mut r = PartRegistrar::new("chemlib");
        r.declare_mod_registry("chemical").unwrap();
        assert!(r.declare_mod_registry("chemlib:chemical").is_err(), "twice");
        assert!(
            r.declare_mod_registry("minecraft:chemical").is_err(),
            "not its namespace"
        );
        assert_eq!(
            r.register_mod_registry_entry("chemlib:chemical", "chemlib:water"),
            Ok(0)
        );
        r.mod_id = "addon";
        assert_eq!(
            r.register_mod_registry_entry("chemlib:chemical", "addon:plasma"),
            Ok(1)
        );
        assert_eq!(
            r.register_mod_registry_entry("chemlib:chemical", "plasma2"),
            Ok(2),
            "bare name"
        );
        assert!(
            r.register_mod_registry_entry("chemlib:chemical", "addon:plasma")
                .is_err(),
            "twice"
        );
        assert!(
            r.register_mod_registry_entry("chemlib:chemical", "chemlib:fake")
                .is_err(),
            "not its namespace"
        );
        assert!(
            r.register_mod_registry_entry("chemlib:nothing", "addon:x")
                .is_err(),
            "undeclared"
        );
        let table = &r.parts.mod_registries[0];
        assert_eq!(
            (table.name.as_str(), table.owner),
            ("chemlib:chemical", "chemlib")
        );
        assert_eq!(table.slot("addon:plasma2"), Some(2));
        assert_eq!(r.refused.len(), 5);
    }

    #[test]
    fn installed_mod_registries_read_the_installed_table() {
        let mut r = PartRegistrar::new("chemlib");
        r.declare_mod_registry("chemical3").unwrap();
        r.register_mod_registry_entry("chemlib:chemical3", "chemlib:water")
            .unwrap();
        install_registrar(r, &crate::parts::tests::rule_schema()).unwrap();
        let table = mod_vocab::__private::mod_registry("chemlib:chemical3").unwrap();
        assert_eq!(table.slot("chemlib:water"), Some(0));
        assert_eq!(mod_vocab::__private::mod_registries().len(), 1);
    }

    #[test]
    fn the_typed_registry_keeps_values_by_slot() {
        static CHEMICALS: crate::ModRegistry<u32> = crate::ModRegistry::new("chemlib:chemical2");
        let mut r = PartRegistrar::new("chemlib");
        CHEMICALS.declare(&mut r).unwrap();
        let water = CHEMICALS
            .register(&mut r, "chemlib:water", 0x3f76e4)
            .unwrap();
        assert!(
            CHEMICALS.register(&mut r, "bare", 1).is_err(),
            "a full name"
        );
        r.mod_id = "addon";
        let plasma = CHEMICALS
            .register(&mut r, "addon:plasma", 0xff00ff)
            .unwrap();
        assert_eq!(
            (CHEMICALS.get(water), CHEMICALS.get(plasma)),
            (Some(0x3f76e4), Some(0xff00ff))
        );
        assert_eq!(CHEMICALS.slot("addon:plasma"), Some(plasma));
        assert_eq!(
            CHEMICALS.entries(),
            vec![(0, "chemlib:water".into()), (1, "addon:plasma".into())]
        );
    }
}
