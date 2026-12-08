use super::*;

impl Game<'_> {
    /// The way the player `entity` lies in the bed at `pos`; `direction` arrives holding the
    /// bed's `facing`. Read-only. Server-side.
    pub(in crate::game) fn native_sleeping_direction(
        &self,
        entity: LivingRef,
        pos: [i32; 3],
        direction: &mut Option<Direction>,
    ) {
        self.fire_sleeping_direction(entity, pos, direction);
    }
}
