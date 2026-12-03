use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IItemExtension.isGazeDisguise`: does `stack`, worn on the head, hide its wearer from
    /// endermen and creakings? `disguise` arrives with the tag's answer
    /// (`#minecraft:gaze_disguise_equipment`); the parts of the stack's item may set it. Asked once
    /// per item when parts install (`resolve_item_flags`), with the item's default stack. Server-side.
    #[inline(never)]
    pub(in crate::game) fn native_is_gaze_disguise(&self, stack: &ItemStack, disguise: &mut bool) {
        self.fire_is_gaze_disguise(stack, disguise);
    }
}
