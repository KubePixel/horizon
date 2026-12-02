use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IClientMobEffectExtensions.extractInventoryIcon`. Client-side.
    pub(in crate::game) fn native_effect_inventory_icon(
        &self,
        call: mod_api::__private::EffectInventoryIconCall<'_>,
    ) {
        self.fire_effect_inventory_icon(call);
    }
}
