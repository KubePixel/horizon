use super::*;
use horizon_protocol::registry::Builtin;
use std::sync::Mutex;

/// The registries told as sealed, so a second seal (a resource reload) clears them first.
static SEALED: Mutex<Vec<String>> = Mutex::new(Vec::new());

impl Game<'_> {
    /// Entry `id` (slot `index`) of mod registry `registry` after it sealed
    /// (`IRegistryExtension.addCallback`).
    pub(in crate::game) fn native_registry_entry_sealed(
        call: mod_api::__private::RegistryEntrySealedCall<'_>,
    ) {
        Self::fire_registry_entry_sealed(call);
    }

    /// Tells the mods every entry of every registry the report holds (the vanilla kinds with
    /// the mods' entries in them, in network-id order), then that it baked. A registry sealed
    /// before is told cleared first. Costs nothing when no mod listens.
    pub(in crate::game) fn tell_builtin_registries_sealed(builtin: &Builtin) {
        use mod_api::HookId;
        let entries = mod_api::__private::listened(HookId::RegistryEntrySealed);
        let baked = mod_api::__private::listened(HookId::RegistryBaked);
        let cleared = mod_api::__private::listened(HookId::RegistryCleared);
        if !(entries || baked || cleared) {
            return;
        }
        let mut sealed = SEALED.lock().unwrap_or_else(|e| e.into_inner());
        if cleared {
            for registry in sealed.iter() {
                Self::native_registry_cleared(mod_api::__private::RegistryClearedCall {
                    registry,
                });
            }
        }
        sealed.clear();
        let mut names: Vec<_> = builtin.registries.keys().collect();
        names.sort();
        for registry in names {
            let ids = &builtin.registries[registry];
            let mut count = 0;
            for (index, id) in ids.names.iter().enumerate().filter(|(_, id)| !id.is_empty()) {
                if entries {
                    Self::native_registry_entry_sealed(
                        mod_api::__private::RegistryEntrySealedCall {
                            registry,
                            id,
                            index: index as u32,
                        },
                    );
                }
                count += 1;
            }
            if baked {
                Self::native_registry_baked(mod_api::__private::RegistryBakedCall {
                    registry,
                    count,
                });
            }
            sealed.push(registry.clone());
        }
    }
}
