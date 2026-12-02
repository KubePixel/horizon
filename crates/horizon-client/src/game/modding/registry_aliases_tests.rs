#![cfg(test)]
//! A mod's registry aliases (NeoForge's `IRegistryExtension.addAlias`): an id the mod retired
//! still loads as the entry that replaced it, from saved chunks, stacks and entities.
use horizon_core::nbt::Tag;
use mod_api::{Hooks, ModEntry, Registrar, RegistrationContext};

struct Refused;

#[mod_api::__subscriptions]
impl Hooks for Refused {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.add_registry_alias("minecraft:block", "oldmod:pipe", "newmod:pipe")
            .unwrap();
        // Not this mod's id, not an aliasable registry, the same old id twice.
        assert!(
            r.add_registry_alias("minecraft:block", "a:b", "foreign:pipe")
                .is_err()
        );
        assert!(
            r.add_registry_alias("minecraft:biome", "a:b", "newmod:b")
                .is_err()
        );
        assert!(
            r.add_registry_alias("minecraft:block", "oldmod:pipe", "newmod:other")
                .is_err()
        );
    }
}

#[test]
fn a_bad_alias_refuses_the_mods() {
    crate::game::in_own_process("game::registry_aliases_tests::a_bad_alias_refuses_the_mods", || {
        let mods: mod_api::Mods = vec![ModEntry::new("newmod", Box::new(Refused))].into();
        mod_platform::testing::with_mods(mods.clone(), || {
            let errors = crate::game::api_values::install_parts(&mods).unwrap_err();
            assert_eq!(errors.len(), 3, "{errors:?}");
        });
    });
}

struct Newmod;

#[mod_api::__subscriptions]
impl Hooks for Newmod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.declare_mod_registry("pipes").unwrap();
        for id in ["newmod:copper", "newmod:iron"] {
            r.register_mod_registry_entry("newmod:pipes", id).unwrap();
        }
        for (registry, old, new) in [
            ("minecraft:block", "oldmod:copper_pipe", "newmod:copper_pipe"),
            ("minecraft:item", "oldmod:copper_pipe", "newmod:copper_pipe"),
            ("minecraft:entity_type", "oldmod:golem", "newmod:golem"),
            ("newmod:pipes", "oldmod:copper", "newmod:copper"),
        ] {
            r.add_registry_alias(registry, old, new).unwrap();
        }
    }
}

#[test]
fn saved_blocks_stacks_and_entities_resolve_their_old_ids() {
    crate::game::in_own_process(
        "game::registry_aliases_tests::saved_blocks_stacks_and_entities_resolve_their_old_ids",
        || {
            use horizon_world::registry::BlockRegistry;
            let facts = r#"{"defaults":{"minecraft:air":0,"newmod:copper_pipe":1,"oldmod:real":2},"states":[
                ["a",false,false,"","minecraft:air"],
                ["c",false,false,"","newmod:copper_pipe"],
                ["r",false,false,"","oldmod:real"]
            ]}"#;
            let registry = BlockRegistry::from_facts_json(facts.as_bytes()).unwrap();
            let mods: mod_api::Mods = vec![ModEntry::new("newmod", Box::new(Newmod))].into();
            mod_platform::testing::with_mods(mods.clone(), || {
                crate::game::api_values::install_parts(&mods).unwrap();
                let id = |name: &str| Tag::compound([("id", Tag::String(name.into()))]);
                let new = registry.default_state("newmod:copper_pipe").unwrap();
                // A chunk palette entry saved under the old id finds the block under the new one.
                assert_eq!(
                    registry.saved_state_id(&id("oldmod:copper_pipe")),
                    Some(new)
                );
                assert_eq!(
                    registry.saved_state_id(&id("newmod:copper_pipe")),
                    Some(new)
                );
                // A stack in an inventory.
                let stack = Tag::compound([
                    ("id", Tag::String("oldmod:copper_pipe".into())),
                    ("count", Tag::Int(3)),
                ]);
                let stack = horizon_items::item_nbt::item_from_nbt(&stack).unwrap();
                assert_eq!((&*stack.item, stack.count), ("newmod:copper_pipe", 3));
                // A saved entity.
                let mut entity = id("oldmod:golem");
                horizon_core::registry_alias::rewrite_id("minecraft:entity_type", &mut entity);
                assert_eq!(entity, id("newmod:golem"));
                // The mod registry resolves it too.
                assert_eq!(
                    horizon_core::registry_alias::resolve("newmod:pipes", "oldmod:copper")
                        .as_deref(),
                    Some("newmod:copper")
                );
                // Callbacks: once registration sealed, every entry of the registry is readable.
                let table = mod_api::__private::mod_registry("newmod:pipes").unwrap();
                assert_eq!(table.entries.len(), 2);

                // The checks run where the registry's ids are known.
                use crate::game::api_values::check_registry_aliases as check;
                check("minecraft:block", |id| registry.default_state(id).is_some()).unwrap();
                let error = check("minecraft:entity_type", |_| false).unwrap_err();
                assert!(error.contains("does not register"), "{error}");
                let error = check("minecraft:block", |id| {
                    id == "newmod:copper_pipe" || id == "oldmod:copper_pipe"
                })
                .unwrap_err();
                assert!(error.contains("real entry"), "{error}");
            });
        },
    );
}
