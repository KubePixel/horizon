use super::*;

impl Game<'_> {
    /// `IEntityExtension.shouldRiderSit`: whether `rider` is drawn sitting on its vehicle
    /// `vehicle` of type `kind`. `sits` arrives true; the vehicle type's entity parts may
    /// clear it.
    #[inline(never)]
    pub(in crate::game) fn native_rider_sits(
        &self,
        kind: &str,
        vehicle: mod_api::EntityRef,
        rider: mod_api::EntityRef,
        sits: &mut bool,
    ) {
        self.fire_rider_sits(kind, vehicle, rider, sits);
    }
}

impl Game<'_> {
    /// The entity type `id` is attached parts by: a mob's or a general row's.
    pub(in crate::game) fn rider_part_kind(&self, id: u32) -> Option<String> {
        if let Some(m) = self.mobs.iter().find(|m| m.id == id) {
            return Some(m.kind.id.to_string());
        }
        let row = self
            .resident_entities
            .general
            .rows
            .iter()
            .find(|r| r.id == id)?;
        Some(
            crate::game::general::general_type_catalog()
                .key(row.type_slot)
                .to_owned(),
        )
    }

    /// Whether the rider `rider` is drawn sitting on `vehicle`: true unless the vehicle
    /// type's entity parts stood it up. Costs nothing while no part listens.
    pub(in crate::game) fn rider_sits(&self, vehicle: u32, rider: u32) -> bool {
        let hook = mod_api::HookId::RiderSits;
        if !mod_api::__private::has_part_hook(hook) {
            return true;
        }
        let Some(kind) = self.rider_part_kind(vehicle) else {
            return true;
        };
        if !mod_api::__private::entity_part_hooked(hook, "rider_sits", &kind) {
            return true;
        }
        let (Some(v), Some(r)) = (self.entity(vehicle), self.entity(rider)) else {
            return true;
        };
        let mut sits = true;
        self.native_rider_sits(&kind, v, r, &mut sits);
        sits
    }

    /// Sets each riding mob's `rider_stands` from the `rider_sits` hook.
    pub(in crate::game) fn sync_rider_poses(&mut self) {
        if !mod_api::__private::has_part_hook(mod_api::HookId::RiderSits) {
            return;
        }
        let stands: Vec<bool> = self
            .mobs
            .iter()
            .map(|m| m.extra.mount.is_some_and(|v| !self.rider_sits(v, m.id)))
            .collect();
        for (m, stands) in self.mobs.iter_mut().zip(stands) {
            m.extra.rider_stands = stands;
        }
    }
}
