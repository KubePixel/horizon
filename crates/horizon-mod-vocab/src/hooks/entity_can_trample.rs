//! The `entity_can_trample` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IEntityExtension.canTrample`: does the entity `entity` of type `kind`, landing
    /// from `distance` blocks on the farmland `state` at `pos`, trample it? `can_trample` arrives
    /// as vanilla's answer: the fall roll beat `distance - 0.5`, the entity is living, a player is
    /// outside spawn protection or a mob may grief, and its box is big enough. A part may set it
    /// either way, so a tiny entity can trample or a heavy one can be spared. It is asked on a
    /// server's every landing on farmland, after the roll is drawn (so the random sequence is
    /// vanilla's), before the global `farmland_trample` listeners, which may still cancel. Only
    /// the `EntityPart`s attached to the entity's type are asked; an entity type with no part
    /// costs one table lookup. The loop `context` of the server; no `Host`; keep the part pure.
    #[hook(
        side = "server",
        contract = "listen",
        context = "loop",
        scope = "entity",
        key = "kind",
        cancellable = false,
        target = "horizon_client_lib::landing::native_entity_can_trample",
        neoforge = "IEntityExtension.canTrample"
    )]
    fn entity_can_trample();
}
