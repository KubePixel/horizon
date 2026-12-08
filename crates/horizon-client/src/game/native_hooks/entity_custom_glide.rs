use super::*;

impl Game<'_> {
    /// Whether the player `entity` may glide with no glider worn; `Some(true)` lets it. Read-only.
    /// Server-side.
    pub(in crate::game) fn native_entity_custom_glide(&self, entity: LivingRef, glide: &mut Option<bool>) {
        self.fire_entity_custom_glide(entity, glide);
    }
}
