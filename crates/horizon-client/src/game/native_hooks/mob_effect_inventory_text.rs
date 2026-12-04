use super::*;

impl Game<'_> {
    /// `IClientMobEffectExtensions.extractInventoryText` for one effect: the parts attached to
    /// `call.effect`. Client-side.
    pub(in crate::game) fn native_mob_effect_inventory_text(
        &self,
        call: mod_api::__private::MobEffectInventoryTextCall<'_>,
    ) {
        self.fire_mob_effect_inventory_text(call);
    }
}
