use super::*;

impl Game<'_> {
    /// `Hud.extractHearts` with its arguments: a mod's `draws` replace vanilla's heart row.
    pub(in crate::game) fn native_health_hearts(
        &mut self,
        call: mod_api::__private::HealthHeartsCall<'_>,
    ) {
        self.fire_health_hearts(call);
    }
}
