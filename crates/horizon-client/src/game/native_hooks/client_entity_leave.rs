use super::*;

impl Game<'_> {
    /// Entity `entity` of type `kind` is leaving this client's level
    /// `dimension`, still readable. Client-side.
    pub(in crate::game) fn native_client_entity_leave(
        &mut self,
        dimension: &str,
        entity: u32,
        kind: &str,
    ) {
        self.fire_client_entity_leave(dimension, entity, kind);
    }
}
