use super::*;

impl Game<'_> {
    /// Entry `id` (slot `index`) of mod registry `registry` after it sealed
    /// (`IRegistryExtension.addCallback`).
    pub(in crate::game) fn native_registry_entry_sealed(
        call: mod_api::__private::RegistryEntrySealedCall<'_>,
    ) {
        Self::fire_registry_entry_sealed(call);
    }
}
