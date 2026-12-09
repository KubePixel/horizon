//! The `vehicle_can_add_passenger` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Whether the mob `vehicle` of type `kind` takes `passenger` as one more rider while
    /// `passengers` already ride it (`Entity.canAddPassenger`, asked by an unforced
    /// `Entity.startRiding`). `allowed` arrives holding vanilla's answer: an empty vehicle for
    /// most mobs, fewer than three riders on a camel, four seats on a happy ghast, and on a
    /// server one player per single-seat mount. Set it true to seat more riders (Ride Together:
    /// a second player behind the owner of a horse while it carries fewer than 2) or false to
    /// keep one out. Asked when a player clicks a mount to ride it (`doPlayerRide` on horses,
    /// camels, llamas, pigs, striders, happy ghasts and nautili; a horse that already carries
    /// a rider is not ridden by a click in vanilla either, so a mod seats the second rider
    /// itself with `entity_start_riding`), for every unforced `entity_start_riding` onto a mob,
    /// and again when a server player's boarding is checked against the vehicle's seats. A
    /// forced boarding (`/ride`, `entity_start_riding(.., true)`) skips the check for mobs as in
    /// vanilla, except a server player's seat check, which asks this hook. Mobs that board
    /// mobs on their own (a baby piglin on a hoglin, jockeys) are not asked. The first
    /// passenger still controls the vehicle; place the others with `passenger_position`.
    /// Read-only. Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        host = "read",
        cancellable = false,
        neoforge = "none (NeoForge has no such event)"
    )]
    fn vehicle_can_add_passenger();
}
