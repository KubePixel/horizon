use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IClientItemExtensions.getArmorTexture`. Client-side.
    pub(in crate::game) fn native_armor_layer_texture(
        &self,
        call: mod_api::__private::ArmorLayerTextureCall<'_>,
    ) {
        self.fire_armor_layer_texture(call);
    }
}
