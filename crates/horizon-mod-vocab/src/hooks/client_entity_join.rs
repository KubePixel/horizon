//! The `client_entity_join` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Entity `entity` (its ID) of type `kind` (`minecraft:pig`) joined this
    /// client's level `dimension` from the server's `AddEntity` packet
    /// (`ClientLevel.addEntity`; NeoForge's `EntityJoinLevelEvent` on the
    /// client, Fabric's `ClientEntityEvents.ENTITY_LOAD`), once it is set up:
    /// helpers that take an entity ID find it. An ID the client held already
    /// leaves first (`client_entity_leave`). Not told for this window's own
    /// player. Only on a client of a server, a LAN guest included; an
    /// integrated world's entities have the server's `entity_join_level`.
    /// Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "EntityJoinLevelEvent",
        cancellable = false,
        fabric = "ClientEntityEvents.ENTITY_LOAD"
    )]
    fn client_entity_join();
}
