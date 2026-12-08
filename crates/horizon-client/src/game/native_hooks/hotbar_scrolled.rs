use super::*;

impl Game<'_> {
    /// The wheel or a bumper moved the selected hotbar slot from `old_slot` to `new_slot`.
    /// Client-side.
    pub(in crate::game) fn native_hotbar_scrolled(&mut self, old_slot: u8, new_slot: u8) {
        self.fire_hotbar_scrolled(old_slot, new_slot);
    }
}
