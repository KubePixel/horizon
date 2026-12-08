use super::*;

impl Game<'_> {
    /// Whether the player `entity` may glide now; `cancel` refuses it. Read-only. Server-side.
    pub(in crate::game) fn native_entity_can_glide(&self, entity: LivingRef, cancel: &mut bool) {
        self.fire_entity_can_glide(entity, cancel);
    }
}
