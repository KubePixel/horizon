use super::*;

impl Game<'_> {
    /// `Entity.positionRider`: the mob `vehicle` of type `kind`, facing `yaw`, seats
    /// `passenger` (its rider at `index`); `seat` arrives holding vanilla's
    /// `getPassengerRidingPosition`. Read-only. Both sides.
    pub(in crate::game) fn native_passenger_position(
        &self,
        vehicle: EntityRef,
        kind: &str,
        passenger: EntityRef,
        index: usize,
        yaw: f32,
        seat: &mut [f64; 3],
    ) {
        self.fire_passenger_position(vehicle, kind, passenger, index, yaw, seat);
    }
}
