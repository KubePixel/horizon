use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IClientMobEffectExtensions.extractHudIcon`: an effect's HUD icon is about to be drawn.
    /// Client-side.
    pub(in crate::game) fn native_effect_hud_icon(
        &self,
        call: mod_api::__private::EffectHudIconCall<'_>,
    ) {
        self.fire_effect_hud_icon(call);
    }
}
