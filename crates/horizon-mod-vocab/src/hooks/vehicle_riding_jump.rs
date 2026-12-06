//! The `vehicle_riding_jump` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// `PlayerRideableJumping.handleStartJump` and `handleStopJump` for a vehicle a mod's
    /// `vehicle_can_jump` allowed: `rider` released the jump bar on `vehicle` with `power`
    /// 1 to 100 (`phase` Start, from START_RIDING_JUMP), or the jump ended (`phase` Stop,
    /// power 0, from STOP_RIDING_JUMP). Told on the server for a remote client's packet and
    /// for the local player of a single-player or LAN host, after the server re-asked
    /// `vehicle_can_jump`. Not told for the natively jumping mounts. A vehicle the rider's
    /// client steers (a boat) loses a server push to that client's position packets: push it
    /// there with `vehicle_jump_released` and `ClientHost::set_local_vehicle_velocity`.
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "none (a Mixin making the vehicle implement PlayerRideableJumping)"
    )]
    fn vehicle_riding_jump();
}
