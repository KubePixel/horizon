use super::*;

impl Game<'_> {
    /// `ServerEntityLevelChangeEvents.AFTER_ENTITY_CHANGE_LEVEL`: `entity`, not
    /// a player, arrived in the level `to` (the one in place) from `from`
    /// (`server_travel.rs`).
    pub(in crate::game) fn native_entity_changed_dimension(
        &mut self,
        entity: EntityRef,
        from: &str,
        to: &str,
    ) {
        self.fire_entity_changed_dimension(entity, from, to);
    }
}
