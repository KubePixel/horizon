use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `RegisterMapDecorationRenderersEvent`: a mod type's decoration is about to be drawn on a
    /// map. Client-side.
    pub(in crate::game) fn native_map_decoration_draw(
        &self,
        call: mod_api::__private::MapDecorationDrawCall<'_>,
    ) {
        self.fire_map_decoration_draw(call);
    }
}
