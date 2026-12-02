use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IClientMobEffectExtensions.extractInventoryText`. Client-side.
    pub(in crate::game) fn native_effect_inventory_text(
        &self,
        call: mod_api::__private::EffectInventoryTextCall<'_>,
    ) {
        self.fire_effect_inventory_text(call);
    }
}
