use super::*;

impl Game<'_> {
    /// Entity `entity` of type `kind` joined this client's level `dimension`
    /// from the server, set up (`ClientLevel.addEntity`). Client-side.
    pub(in crate::game) fn native_client_entity_join(
        &mut self,
        dimension: &str,
        entity: u32,
        kind: &str,
    ) {
        self.fire_client_entity_join(dimension, entity, kind);
    }
}
