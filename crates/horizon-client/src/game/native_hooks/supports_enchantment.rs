use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IItemExtension.supportsEnchantment`: can `enchantment` go on `stack`'s item? `supported`
    /// arrives with vanilla's `Enchantment.isSupportedItem`; the parts of the stack's item may set
    /// it. Asked once per enchantment when parts install (`resolve_supported_enchantments`),
    /// with the item's default stack. Both sides.
    #[inline(never)]
    pub(in crate::game) fn native_supports_enchantment(
        &self,
        stack: &ItemStack,
        enchantment: &str,
        supported: &mut bool,
    ) {
        self.fire_supports_enchantment(stack, enchantment, supported);
    }
}
