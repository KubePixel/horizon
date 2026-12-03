use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IMobEffectExtension.getSortOrder`: an active effect is about to be sorted into the HUD's
    /// or the inventory's list. Client-side.
    pub(in crate::game) fn native_effect_sort_order(
        &self,
        call: mod_api::__private::EffectSortOrderCall<'_>,
    ) {
        self.fire_effect_sort_order(call);
    }
}
