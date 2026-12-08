use super::*;

impl Game<'_> {
    /// The client copy of `entity` of type `kind` ticked (`ClientLevel.tickNonPassenger`).
    /// Client-side.
    pub(in crate::game) fn native_client_entity_tick(&mut self, entity: u32, kind: &str) {
        self.fire_client_entity_tick(entity, kind);
    }
}
