use super::*;

impl Game<'_> {
    /// `BakeCallback`: `registry` baked with `count` entries.
    pub(in crate::game) fn native_registry_baked(call: mod_api::__private::RegistryBakedCall<'_>) {
        Self::fire_registry_baked(call);
    }
}
