//! Armour a mod draws with a model of its own (NeoForge's `IClientItemExtensions.getHumanoidArmorModel`,
//! `getGenericArmorModel`, `setupModelAnimations`): a worn piece whose item has an `ItemPart` with an
//! `armor_model_submit` hook is drawn by it, in the wearer's frame after the mods' entity layers,
//! in place of the equipment-asset layer (`armor_layers` and `mob_armor_layers` leave that piece out).
use super::{Game, native_mob_draw::PlayerRender};
use glam::DVec3;
use horizon_client::{mesher::Vertex, mobs::Mob};
use mod_api::{EquipmentRenderSlot, PosedParts};

/// The armour slots, head to feet, with the names a mod hears.
const SLOTS: [EquipmentRenderSlot; 4] = [
    EquipmentRenderSlot::Head,
    EquipmentRenderSlot::Chest,
    EquipmentRenderSlot::Legs,
    EquipmentRenderSlot::Feet,
];

impl Game<'_> {
    /// Whether a part of a worn item's draws its model, so its equipment layer is left out.
    pub(in crate::game) fn draws_own_armor_model(item: &str) -> bool {
        mod_api::__private::item_listens(mod_api::HookId::ArmorModelSubmit, item)
    }

    /// What `mob` wears (`local`: this window's own player, whose armour the game keeps itself)
    /// that a mod draws a model for, head to feet. One flag check when no mod has such a part.
    fn armor_model_stacks<'a>(
        &'a self,
        mob: &'a Mob,
        local: bool,
    ) -> Vec<(EquipmentRenderSlot, &'a horizon_client::items::ItemStack)> {
        if !mod_api::__private::has_scoped_hook(mod_api::HookId::ArmorModelSubmit) {
            return Vec::new();
        }
        let worn = |i: usize| {
            if local {
                self.armor[i].as_ref()
            } else {
                mob.extra.slot_stack(horizon_items::equipment::ARMOR[i])
            }
        };
        (0..4)
            .filter_map(|i| Some((SLOTS[i], worn(i)?)))
            .filter(|(_, stack)| Self::draws_own_armor_model(&stack.item))
            .collect()
    }

    /// Whether the draw must keep `mob`'s posed parts for a worn armour model.
    pub(in crate::game) fn armor_models_worn(&self, mob: &Mob, local: bool) -> bool {
        !self.armor_model_stacks(mob, local).is_empty()
    }

    /// Draws the armour models mods supply for what `mob` wears, each from the wearer's frame.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::game) fn mod_armor_model_geometry(
        &self,
        mob: &Mob,
        who: Option<&PlayerRender<'_>>,
        parts: Option<&PosedParts>,
        partial: f32,
        camera: DVec3,
        light: u32,
        out: &mut Vec<Vertex>,
    ) {
        let local = who.is_some_and(|who| who.local);
        for (slot, stack) in self.armor_model_stacks(mob, local) {
            self.mod_entity_draw(mob, local, partial, camera, light, out, |render, draw| {
                self.native_armor_model_submit(stack, slot, render, parts, draw);
            });
        }
    }
}
