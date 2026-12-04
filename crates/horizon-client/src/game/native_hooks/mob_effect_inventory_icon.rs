use super::*;

impl Game<'_> {
    /// `IClientMobEffectExtensions.extractInventoryIcon` for one effect: the parts attached to
    /// `call.effect`. Client-side.
    pub(in crate::game) fn native_mob_effect_inventory_icon(
        &self,
        call: mod_api::__private::MobEffectInventoryIconCall<'_>,
    ) {
        self.fire_mob_effect_inventory_icon(call);
    }
}
