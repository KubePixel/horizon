//! The `client_entity_event` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The client is about to handle entity event `event` of `entity`, of type `kind` (vanilla's
    /// `Entity.handleEntityEvent` and its overrides, such as `Snowball` and `ThrownEgg`'s event 3
    /// crumbs, which Fabric mods such as Subtle Effects and EG Particle Interactions patch with
    /// Mixin; `EntityEvent` lists the ids). Cancel (return `Flow::Cancel`) and the client plays
    /// nothing for it; a mod can draw its own effect through the host instead. On a server's
    /// client, told for each entity event packet of an entity the client knows (its own player
    /// included) before anything is played. In a world the window runs itself, told for each event
    /// the world broadcasts, and a cancel stops what the window plays for it as its own client (a
    /// thrown snowball's or egg's crumbs, honey crumbs, a totem, a fox's eating crumbs, a
    /// guardian's hum and the like); the guests are still sent the event, and effects such a world
    /// plays at the moment itself rather than from the event are not stopped. Client-side.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "cancel",
        neoforge = "none (vanilla Entity.handleEntityEvent; NeoForge adds no event for it)"
    )]
    fn client_entity_event();
}
