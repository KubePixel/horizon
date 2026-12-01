use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IItemExtension.canWalkOnPowderedSnow`: do boots `stack` let a player stand on powder snow?
    /// `walks` arrives with vanilla's answer; the parts of the stack's item may set it. Both sides.
    #[inline(never)]
    pub(in crate::game) fn native_can_walk_on_powdered_snow(&self, stack: &ItemStack, walks: &mut bool) {
        self.fire_can_walk_on_powdered_snow(stack, walks);
    }
}
