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

    /// Whether a Horizon server told this client (`horizon:rider_poses`) that `rider` stands.
    pub(in crate::game) fn server_stands_rider(&self, rider: u32) -> bool {
        self.remote
            .as_ref()
            .is_some_and(|r| r.standing_riders.contains(&rider))
    }

    /// The riders of this host's guests and mobs that their vehicles' parts stand up, sorted:
    /// what the host tells its Horizon guests (`horizon:rider_poses`).
    pub(in crate::game) fn standing_riders_to_tell(
        &self,
        riding: &horizon_client::lan::entity::Riding,
    ) -> Vec<i32> {
        if !mod_api::__private::has_part_hook(mod_api::HookId::RiderSits) {
            return Vec::new();
        }
        let mut out: Vec<i32> = riding
            .vehicle
            .iter()
            .filter(|&(&rider, &vehicle)| !self.rider_sits(vehicle as u32, rider as u32))
            .map(|(&rider, _)| rider)
            .collect();
        out.sort_unstable();
        out
    }

    /// `horizon:rider_poses`: tells every guest which riders their vehicles' parts stand up
    /// (`shouldRiderSit`), when that or the guest count changed. A vanilla guest ignores it.
    pub(in crate::game) fn tell_rider_poses(&mut self) {
        let Some(host) = self.lan.as_ref() else {
            return;
        };
        let standing = self.standing_riders_to_tell(&host.hub.riding);
        let told = (standing, host.hub.guests.as_slice().len());
        if told == host.rider_poses_told {
            return;
        }
        let Some(host) = self.lan.as_mut() else {
            return;
        };
        // Nothing is sent while the set is empty and was empty.
        if !(told.0.is_empty() && host.rider_poses_told.0.is_empty()) {
            host.hub.broadcast(&horizon_protocol::packets::play::Clientbound::CustomPayload(
                horizon_protocol::packets::configuration::CustomPayload {
                    channel: horizon_protocol::rider_poses::CHANNEL.into(),
                    data: horizon_protocol::rider_poses::encode(&told.0),
                },
            ));
        }
        host.rider_poses_told = told;
    }

    /// Sets each riding mob's `rider_stands` from the `rider_sits` hook.
    pub(in crate::game) fn sync_rider_poses(&mut self) {
        // A client also follows a server's word (`horizon:rider_poses`), including its clearing.
        if self.remote.is_none() && !mod_api::__private::has_part_hook(mod_api::HookId::RiderSits) {
            return;
        }
        let stands: Vec<bool> = self
            .mobs
            .iter()
            .map(|m| {
                m.extra.mount.is_some_and(|v| !self.rider_sits(v, m.id))
                    || self.server_stands_rider(m.id)
            })
            .collect();
        for (m, stands) in self.mobs.iter_mut().zip(stands) {
            m.extra.rider_stands = stands;
        }
    }
}
