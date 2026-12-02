use super::*;

impl Game<'_> {
    /// `IClientItemExtensions.getHumanoidArmorModel` / `getGenericArmorModel` /
    /// `setupModelAnimations`: the parts of worn armour `stack`'s item draw its model for `slot`,
    /// with the wearer's render state, its posed humanoid parts and a draw posed at its feet.
    /// Client-side.
    pub(in crate::game) fn native_armor_model_submit(
        &self,
        stack: &ItemStack,
        slot: mod_api::EquipmentRenderSlot,
        entity: &MobRender<'_>,
        parts: Option<&PosedParts>,
        draw: &mut BlockEntityDraw,
    ) {
        self.fire_armor_model_submit(stack, slot, entity, parts, draw);
    }
}
