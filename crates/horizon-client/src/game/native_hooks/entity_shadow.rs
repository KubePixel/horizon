use super::*;

impl Game<'_> {
    /// `EntityRenderDispatcher.renderShadow`: a mob's shadow `radius` and `opacity`, which a mod
    /// may change, or `cancel` to skip. Client-side.
    pub(in crate::game) fn native_entity_shadow(
        &self,
        entity: mod_api::EntityRef,
        radius: &mut f32,
        opacity: &mut f32,
        cancel: &mut bool,
    ) {
        self.fire_entity_shadow(entity, radius, opacity, cancel);
    }
}
