use super::*;

impl Game<'_> {
    /// `IEntityExtension.canRiderInteract`: whether the local player riding `vehicle` of
    /// type `kind` may use items and attack. `allowed` arrives true; the vehicle type's
    /// entity parts may clear it.
    #[inline(never)]
    pub(in crate::game) fn native_rider_can_interact(
        &self,
        kind: &str,
        vehicle: mod_api::EntityRef,
        allowed: &mut bool,
    ) {
        self.fire_rider_can_interact(kind, vehicle, allowed);
    }

    /// Whether the local player's ride lets it use items and attack: true unless the
    /// vehicle type's entity parts refuse. Costs nothing while no part listens.
    pub(in crate::game) fn rider_may_interact(&self) -> bool {
        self.ride_lets_interact(self.riding)
    }

    /// [`Self::rider_may_interact`] for guest `gi` of the hub: the host asks the vehicle's
    /// parts for every rider, as the clicks arrive.
    pub(in crate::game) fn guest_rider_may_interact(&self, gi: usize) -> bool {
        let vehicle = self
            .lan
            .as_ref()
            .and_then(|host| host.hub.guests.as_slice().get(gi)?.vehicle);
        self.ride_lets_interact(vehicle)
    }

    fn ride_lets_interact(&self, vehicle: Option<u32>) -> bool {
        let hook = mod_api::HookId::RiderCanInteract;
        let Some(vehicle) = vehicle else {
            return true;
        };
        if !mod_api::__private::has_part_hook(hook) {
            return true;
        }
        let Some(kind) = self.rider_part_kind(vehicle) else {
            return true;
        };
        if !mod_api::__private::entity_part_hooked(hook, "rider_can_interact", &kind) {
            return true;
        }
        let Some(v) = self.entity(vehicle) else {
            return true;
        };
        let mut allowed = true;
        self.native_rider_can_interact(&kind, v, &mut allowed);
        allowed
    }
}
