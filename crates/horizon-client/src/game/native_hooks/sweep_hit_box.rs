use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IItemExtension.getSweepHitBox`: the box a sweep of weapon `stack` hits around the
    /// target box `target_min..target_max`. `hit_min..hit_max` arrive with vanilla's box; the
    /// parts of the stack's item may set it.
    #[inline(never)]
    pub(in crate::game) fn native_sweep_hit_box(
        &self,
        stack: &ItemStack,
        target_min: [f64; 3],
        target_max: [f64; 3],
        hit_min: &mut [f64; 3],
        hit_max: &mut [f64; 3],
    ) {
        self.fire_sweep_hit_box(stack, target_min, target_max, hit_min, hit_max);
    }
}
