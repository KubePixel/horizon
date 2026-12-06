//! The `vehicle_jump_released` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The local player released the jump bar on `vehicle`, a vehicle a mod's
    /// `vehicle_can_jump` allowed, with `power` 1 to 100: the client half of
    /// `vehicle_riding_jump`'s Start. It exists because the client that steers a boat owns its
    /// position, so a mod pushes the vehicle here (`ClientHost::set_local_vehicle_velocity`)
    /// instead of on the server, where the push is overwritten by the steering client's next
    /// move packet. Fires once per release, on the client that released it (single-player
    /// and remote alike), before the packet goes out.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "none (a Mixin on the vehicle's onPlayerJump)"
    )]
    fn vehicle_jump_released();
}
