use super::*;

impl Game<'_> {
    /// One picture-in-picture element, drawn into the geometry of its own off-screen target.
    pub(in crate::game) fn native_render_picture_in_picture(
        &self,
        element: &mod_api::PictureInPictureElement,
        size: [f32; 2],
        draw: &mut horizon_client::world_geometry::WorldGeometry,
    ) {
        self.fire_render_picture_in_picture(element, size, draw);
    }
}
