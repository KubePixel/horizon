//! The `passenger_position` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The mob `vehicle` of type `kind` seats `passenger`, its rider at `index` in
    /// `getPassengers` (0 the first, controlling one), after it moved (`Entity.positionRider`).
    /// `seat` arrives holding vanilla's `getPassengerRidingPosition` in world coordinates: the
    /// vehicle type's passenger attachment for that index, turned with the vehicle's `yaw`
    /// (degrees). Move `seat` and the passenger sits there; as in vanilla its own vehicle
    /// attachment (a player's 0.6 blocks) is still taken off below it. Ride Together puts index
    /// 1 half a block behind: `seat[0] += sin(yaw) * 0.5`, `seat[2] -= cos(yaw) * 0.5` with
    /// `yaw` in radians. Asked for mobs riding mobs (the server, and a client for the mobs it
    /// shows) and for a player riding a mob (the server for its players, and each client for
    /// its own player, so register on both sides and answer the same way). Not asked for boats,
    /// minecarts, other vehicles, or a client's copies of other players. Asked every tick for
    /// each such rider while a mod listens: answer fast, from the inputs. Read-only.
    #[hook(
        side = "both",
        contract = "listen",
        host = "read",
        cancellable = false,
        neoforge = "none (NeoForge has no such event)"
    )]
    fn passenger_position();
}
