use super::*;

/// The hook points of a riding jump on a vehicle a mod names (see `modding/vehicle_jump.rs`).
impl Game<'_> {
    /// `PlayerRideableJumping.canJump` for a vehicle the game does not jump natively: a mod
    /// sets `can_jump`.
    pub(in crate::game) fn native_vehicle_can_jump(
        &self,
        vehicle: mod_api::EntityRef,
        rider: mod_api::PlayerRef,
        can_jump: &mut bool,
    ) {
        self.fire_vehicle_can_jump(vehicle, rider, can_jump);
    }
    /// `handleStartJump` or `handleStopJump` of such a vehicle, on the server.
    pub(in crate::game) fn native_vehicle_riding_jump(
        &mut self,
        vehicle: mod_api::EntityRef,
        rider: mod_api::PlayerRef,
        power: i32,
        phase: mod_api::RidingJumpPhase,
    ) {
        self.fire_vehicle_riding_jump(vehicle, rider, power, phase);
    }
    /// The client half of a released jump bar on such a vehicle.
    pub(in crate::game) fn native_vehicle_jump_released(
        &mut self,
        vehicle: mod_api::EntityRef,
        power: i32,
    ) {
        self.fire_vehicle_jump_released(vehicle, power);
    }
}
