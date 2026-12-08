use super::*;

impl Game<'_> {
    /// The client's living entity `entity` of type `kind` is about to swing `hand`
    /// (`LivingEntity.swing`); set `canceled` and no swing starts. Client-side.
    pub(in crate::game) fn native_living_swing_client(
        &mut self,
        entity: u32,
        kind: &str,
        hand: Hand,
        canceled: &mut bool,
    ) {
        self.fire_living_swing_client(entity, kind, hand, canceled);
    }

    /// Whether a mod canceled the swing of `hand` by `entity`; false at once while no mod listens.
    pub(in crate::game) fn living_swing_client(&mut self, entity: u32, kind: &str, hand: Hand) -> bool {
        let mut canceled = false;
        if mod_api::__private::listened(mod_api::HookId::LivingSwingClient) {
            self.native_living_swing_client(entity, kind, hand, &mut canceled);
        }
        canceled
    }
}
