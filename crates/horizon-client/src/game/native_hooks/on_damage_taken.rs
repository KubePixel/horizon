use super::*;

impl HitLevel<'_> {
    /// `ILivingEntityExtension.onDamageTaken`: entity `entity` of type `kind` was hurt by the hit
    /// `container` describes; the entity type's parts are told, at `living_damage_post`'s moment.
    pub(in crate::game) fn native_on_damage_taken(
        &mut self,
        entity: i32,
        kind: &str,
        source: &HurtSource<'_>,
        container: &mod_api::DamageContainer,
    ) {
        self.fire_on_damage_taken(entity, kind, source, container);
    }
}
