#![cfg(test)]
//! A mod hears each entry of a registry mods declared when the registry seals, in registration
//! order (`registry_entry_sealed`, `IRegistryExtension.addCallback`).
use mod_api::{Hooks, ModEntry, Registrar, RegistrationContext};
use std::sync::{Arc, Mutex};

struct Chemlib;
#[mod_api::__subscriptions]
impl Hooks for Chemlib {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.declare_mod_registry("chemical").unwrap();
        for id in ["chemlib:water", "chemlib:steam"] {
            r.register_mod_registry_entry("chemlib:chemical", id).unwrap();
        }
    }
}

struct Addon(Arc<Mutex<Vec<(String, String, u32)>>>);
#[mod_api::__subscriptions]
impl Hooks for Addon {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_mod_registry_entry("chemlib:chemical", "addon:plasma")
            .unwrap();
    }
    fn registry_entry_sealed(&self, event: &mut mod_api::RegistryEntrySealedEvent<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((event.registry.into(), event.id.into(), event.index));
    }
}

#[test]
#[ignore = "daily"]
fn each_entry_of_a_sealed_mod_registry_is_told_in_registration_order() {
    crate::game::in_own_process(
        "game::registry_entry_sealed_tests::each_entry_of_a_sealed_mod_registry_is_told_in_registration_order",
        || {
            let seen = Arc::default();
            let mods: mod_api::Mods = vec![
                ModEntry::new("chemlib", Box::new(Chemlib)),
                ModEntry::new("addon", Box::new(Addon(Arc::clone(&seen)))),
            ]
            .into();
            mod_platform::testing::with_mods(mods.clone(), || {
                crate::game::api_values::install_parts(&mods).unwrap();
            });
            let told: Vec<(String, String, u32)> = seen.lock().unwrap().clone();
            let expected: Vec<(String, String, u32)> = [
                ("chemlib:chemical", "chemlib:water", 0),
                ("chemlib:chemical", "chemlib:steam", 1),
                ("chemlib:chemical", "addon:plasma", 2),
            ]
            .map(|(a, b, c)| (a.into(), b.into(), c))
            .into();
            assert_eq!(told, expected);
        },
    );
}
