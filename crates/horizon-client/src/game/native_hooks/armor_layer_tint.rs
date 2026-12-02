use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IClientItemExtensions.getArmorLayerTintColor`: layer `layer` of the armour `stack` is
    /// drawn tinted `tint` (`0xAARRGGBB`, 0 leaves it out); the parts of its item may change it.
    /// Client-side.
    #[inline(never)]
    pub(in crate::game) fn native_armor_layer_tint(
        &self,
        stack: &ItemStack,
        layer: u32,
        tint: &mut u32,
    ) {
        self.fire_armor_layer_tint(stack, layer, tint);
    }
}
