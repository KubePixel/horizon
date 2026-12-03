use super::*;

impl Game<'_> {
    /// `IClientItemExtensions.applyForgeHandTransform`. Client-side: the parts of `stack`'s item
    /// pose the hand; `replace_vanilla` is set when they replace vanilla's own pose for the item.
    pub(in crate::game) fn native_apply_hand_transform(
        &self,
        stack: &mod_api::ItemStack,
        render: &mut mod_api::HandRender<'_>,
        replace_vanilla: &mut bool,
    ) {
        self.fire_apply_hand_transform(stack, render, replace_vanilla);
    }
}

impl Game<'_> {
    /// The hand's view-space matrix `to_world` after the parts of `stack`'s item posed it
    /// (`native_apply_hand_transform`), and whether they replaced vanilla's own pose for it.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::game) fn item_hand_transform(
        &self,
        stack: &ItemStack,
        hand: horizon_client::first_person::Hand,
        partial: f32,
        interpolated_pitch: f32,
        swing: f32,
        equip: f32,
        packed: u32,
        to_world: glam::Mat4,
    ) -> (glam::Mat4, bool) {
        use crate::game::api_values::TryIntoApi;
        if !mod_api::__private::item_listens(mod_api::HookId::ApplyHandTransform, &stack.item) {
            return (to_world, false);
        }
        let Ok(api_stack) = stack.try_into_api() else {
            return (to_world, false);
        };
        let mut render = mod_api::HandRender {
            player: self.own_uuid(),
            player_entity_id: self.own_entity_id(),
            hand,
            stack: Some(&api_stack),
            partial,
            interpolated_pitch,
            swing,
            equip,
            packed_light: packed,
            translation: [0.0; 3],
            rotation: [0.0; 3],
            scale: 1.0,
        };
        let mut replace_vanilla = false;
        self.native_apply_hand_transform(&api_stack, &mut render, &mut replace_vanilla);
        let [x, y, z] = render.translation;
        let [pitch, yaw, roll] = render.rotation;
        let pose = [x, y, z, pitch, yaw, roll, render.scale];
        if pose == [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0] {
            (to_world, replace_vanilla)
        } else {
            (to_world * hand_pose_matrix(pose), replace_vanilla)
        }
    }
}
