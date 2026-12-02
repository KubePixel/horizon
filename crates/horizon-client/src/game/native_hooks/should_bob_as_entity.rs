use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IClientItemExtensions.shouldBobAsEntity` for a dropped item's `stack`: `bob` arrives true; the
    /// parts of its item may clear it. Client-side.
    #[inline(never)]
    pub(in crate::game) fn native_should_bob_as_entity(&self, stack: &ItemStack, bob: &mut bool) {
        self.fire_should_bob_as_entity(stack, bob);
    }
}
