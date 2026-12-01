use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IItemExtension.canBeHurtBy`: can `stack` be hurt by `damage_type`? `hurt` arrives with
    /// vanilla's answer; the parts of the stack's item may set it. Server-side.
    #[inline(never)]
    pub(in crate::game) fn native_can_be_hurt_by(
        &self,
        stack: &ItemStack,
        damage_type: &str,
        hurt: &mut bool,
    ) {
        self.fire_can_be_hurt_by(stack, damage_type, hurt);
    }
}
