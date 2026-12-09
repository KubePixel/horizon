use super::*;

impl Game<'_> {
    /// `Entity.canAddPassenger`: may the mob `vehicle` of type `kind` take `passenger` while
    /// `passengers` ride it? `allowed` arrives holding vanilla's answer. Read-only. Server-side.
    pub(in crate::game) fn native_vehicle_can_add_passenger(
        &self,
        vehicle: EntityRef,
        kind: &str,
        passenger: EntityRef,
        passengers: usize,
        allowed: &mut bool,
    ) {
        self.fire_vehicle_can_add_passenger(vehicle, kind, passenger, passengers, allowed);
    }
}
