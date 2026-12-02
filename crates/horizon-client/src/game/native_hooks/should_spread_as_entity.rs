use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IClientItemExtensions.shouldSpreadAsEntity` for a dropped item's `stack`: `spread` arrives true; the
    /// parts of its item may clear it. Client-side.
    #[inline(never)]
    pub(in crate::game) fn native_should_spread_as_entity(
        &self,
        stack: &ItemStack,
        spread: &mut bool,
    ) {
        self.fire_should_spread_as_entity(stack, spread);
    }
}
