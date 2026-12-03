//! The `can_start_swimming` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IEntityExtension.canStartSwimming`: does the mob `entity` of type `kind`,
    /// in a fluid, swim in it (water's movement: drag, stroke, floating up)? `swims` arrives as
    /// the fluid's answer (water, or a mod fluid declaring `can_swim`); set it false to make the
    /// mob move as in air in that fluid, or true to make it swim in lava. Only the `EntityPart`s
    /// attached to the mob's type are asked, once a tick (before its move) while it is in a
    /// fluid; an entity type with no part costs one table lookup. Mobs only: a player's
    /// admission is `can_swim_in_fluid`. Server-side, read-only `Host`.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "entity",
        key = "kind",
        host = "read",
        neoforge = "IEntityExtension.canStartSwimming"
    )]
    fn can_start_swimming();
}
