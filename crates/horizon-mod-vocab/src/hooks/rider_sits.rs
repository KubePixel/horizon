//! The `rider_sits` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IEntityExtension.shouldRiderSit`: is `rider`, a passenger of the entity
    /// `vehicle` of type `kind`, drawn sitting? `sits` arrives true (every passenger sits, as
    /// vanilla draws it); set it false and the rider is drawn standing on its vehicle, in the
    /// pose it would have off it. Only the `EntityPart`s attached to the vehicle's type are
    /// asked, once a tick for each of its riders that the game draws (a mob or the local
    /// player), so answer from the two entities alone. A LAN or Horizon server also asks it for
    /// every rider it hosts and sends the standing ones to its Horizon clients in the
    /// `horizon:rider_poses` payload, so other players are drawn by the same answer; a vanilla
    /// client keeps drawing them sitting. An entity type with no part costs one
    /// table lookup. Asked where the game sets a rider's pose for drawing; the rider's box,
    /// seat and dismount are not affected.
    #[hook(
        side = "both",
        contract = "listen",
        scope = "entity",
        key = "kind",
        host = "read",
        neoforge = "IEntityExtension.shouldRiderSit"
    )]
    fn rider_sits();
}
