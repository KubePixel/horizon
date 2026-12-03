use super::*;

impl Game<'_> {
    /// One feature type's features of this frame, drawn after its stage.
    pub(in crate::game) fn native_render_features(
        &self,
        feature_type: &str,
        features: &[mod_api::RenderFeature],
        view: &mod_api::WorldRenderView,
        draw: &mut horizon_client::world_geometry::WorldGeometry,
    ) {
        self.fire_render_features(feature_type, features, view, draw);
    }
}
