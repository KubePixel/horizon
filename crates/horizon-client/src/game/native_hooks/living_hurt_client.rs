use super::*;

impl Game<'_> {
    /// The client played the hurt animation of `entity` of type `kind` from the server's damage
    /// event of type `damage_type` (`LivingEntity.handleDamageEvent`). Client-side.
    pub(in crate::game) fn native_living_hurt_client(
        &mut self,
        entity: u32,
        kind: &str,
        damage_type: Option<&str>,
    ) {
        self.fire_living_hurt_client(entity, kind, damage_type);
    }
}
