//! The `rider_can_interact` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IEntityExtension.canRiderInteract`: may the local player riding the entity
    /// `vehicle` of type `kind` use items and attack? `allowed` arrives true; set it false
    /// and the player's clicks do nothing while the ride lasts, as the hands of a player
    /// paddling a boat do (`LocalPlayer.isHandsBusy`). Only the `EntityPart`s attached to the
    /// vehicle's type are asked, each time the game checks the hands (every click and
    /// every tick of the held-item animation), so answer from the entities alone. The host of a
    /// LAN or Horizon server asks it too when a guest's use or attack request arrives, and
    /// refuses the request for a rider whose vehicle's part says no. An entity
    /// type with no part costs one table lookup.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "entity",
        key = "kind",
        neoforge = "IEntityExtension.canRiderInteract"
    )]
    fn rider_can_interact();
}
