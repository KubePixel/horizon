//! The `client_entity_leave` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Entity `entity` (its ID) of type `kind` is leaving this client's level
    /// `dimension` (NeoForge's `EntityLeaveLevelEvent` on the client, Fabric's
    /// `ClientEntityEvents.ENTITY_UNLOAD`), still readable, just before it is
    /// freed. Told on every route an entity leaves by: the server's
    /// `RemoveEntities` packet, an item picked up, its ID added again, and
    /// the client level going (a dimension change, a respawn into another
    /// level, leaving the server), so a listener never keeps state for an
    /// entity that is gone. Not told for this window's own player. Only on a
    /// client of a server, a LAN guest included. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "EntityLeaveLevelEvent",
        cancellable = false,
        fabric = "ClientEntityEvents.ENTITY_UNLOAD"
    )]
    fn client_entity_leave();
}
