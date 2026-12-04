use super::*;

impl Game<'_> {
    /// `ClearCallback`: `registry` is about to be sealed again.
    pub(in crate::game) fn native_registry_cleared(
        call: mod_api::__private::RegistryClearedCall<'_>,
    ) {
        Self::fire_registry_cleared(call);
    }
}
