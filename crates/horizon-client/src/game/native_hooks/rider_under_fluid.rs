use super::*;

impl Game<'_> {
    /// `IEntityExtension.canBeRiddenUnderFluidType`: whether `rider` may stay on `vehicle` of
    /// type `kind` with its eyes in `fluid`. `stays` arrives as vanilla's answer; the vehicle
    /// type's entity parts may change it.
    #[inline(never)]
    pub(in crate::game) fn native_rider_under_fluid(
        &self,
        kind: &str,
        vehicle: mod_api::EntityRef,
        rider: mod_api::EntityRef,
        fluid: &str,
        stays: &mut bool,
    ) {
        self.fire_rider_under_fluid(kind, vehicle, rider, fluid, stays);
    }

    /// Whether the mount `vehicle` throws `rider` off in water: the tag's answer, then the
    /// vehicle type's entity parts. Costs nothing while no part listens.
    pub(in crate::game) fn mount_throws_rider(
        &self,
        vehicle: u32,
        rider: u32,
        tagged: bool,
    ) -> bool {
        let hook = mod_api::HookId::RiderUnderFluid;
        if !mod_api::__private::has_part_hook(hook) {
            return tagged;
        }
        let Some(kind) = self.rider_part_kind(vehicle) else {
            return tagged;
        };
        if !mod_api::__private::entity_part_hooked(hook, "rider_under_fluid", &kind) {
            return tagged;
        }
        let (Some(v), Some(r)) = (self.entity(vehicle), self.entity(rider)) else {
            return tagged;
        };
        let mut stays = !tagged;
        self.native_rider_under_fluid(&kind, v, r, "minecraft:water", &mut stays);
        !stays
    }
}
