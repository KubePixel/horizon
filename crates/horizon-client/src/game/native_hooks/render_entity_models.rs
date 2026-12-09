use super::*;

impl Game<'_> {
    /// The models vanilla entity `entity` of type `kind` is about to draw this frame
    /// (`SubmitNodeCollection.submitModel`): its body, then its layers, each of which a mod may
    /// retexture, recolour, give another render type or an emissive pass, or cancel. Client-side.
    pub(in crate::game) fn native_render_entity_models(
        &self,
        entity: u32,
        kind: &str,
        models: &mut Vec<mod_api::ModelSubmit>,
    ) {
        self.fire_render_entity_models(entity, kind, models);
    }
}
