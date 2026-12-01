use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IItemExtension.doesSneakBypassUse`: may a sneaking player holding `stack` still use the
    /// block at `pos`? `bypass` arrives `false`; the parts of the stack's item may set it. Both
    /// sides.
    #[inline(never)]
    pub(in crate::game) fn native_does_sneak_bypass_use(
        &self,
        stack: &ItemStack,
        pos: [i32; 3],
        bypass: &mut bool,
    ) {
        self.fire_does_sneak_bypass_use(stack, pos, bypass);
    }
}
