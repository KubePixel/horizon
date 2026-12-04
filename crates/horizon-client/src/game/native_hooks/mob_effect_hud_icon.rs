use super::*;

impl Game<'_> {
    /// `IClientMobEffectExtensions.extractHudIcon` for one effect: the parts attached to
    /// `call.effect`. Client-side.
    pub(in crate::game) fn native_mob_effect_hud_icon(
        &self,
        call: mod_api::__private::MobEffectHudIconCall<'_>,
    ) {
        self.fire_mob_effect_hud_icon(call);
    }
}
