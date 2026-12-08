//! The `client_entity_tick` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The client copy of entity `entity` of type `kind` ticked (`ClientLevel.tickNonPassenger`
    /// and `tickPassenger`, after `Entity.tick`): once per client tick for every entity the
    /// server added to this client's level, riders included, in entity ID order, after all of
    /// them moved. A level whose tick rate is frozen ticks only its players. Not told for the
    /// window's own player (`player_tick_post`). The client counterpart of the server's
    /// `entity_tick_post`; NeoForge's `EntityTickEvent` on the client. Fabric has no event here;
    /// Fabric mods (PuzzlesLib, Subtle Effects) mixin into `ClientLevel.tickNonPassenger`.
    /// Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "EntityTickEvent.Post",
        cancellable = false
    )]
    fn client_entity_tick();
}
