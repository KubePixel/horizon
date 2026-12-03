use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IItemExtension.getEntityLifespan`: the despawn age of a dropped `stack`. `lifespan`
    /// arrives with vanilla's 6000; the parts of the stack's item may set it. Server-side.
    #[inline(never)]
    pub(in crate::game) fn native_item_lifespan(&self, stack: &ItemStack, lifespan: &mut i32) {
        self.fire_item_lifespan(stack, lifespan);
    }
}
