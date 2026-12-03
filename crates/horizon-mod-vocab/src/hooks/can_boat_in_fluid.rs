//! The `can_boat_in_fluid` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IAbstractBoatExtension.canBoatInFluid`: does the boat `entity` of type `kind`
    /// float in `fluid` (`minecraft:water`, `minecraft:lava` or a mod's fluid)? `can_boat`
    /// arrives as the fluid's answer (water, or a mod fluid declaring `supports_boating`); set it
    /// true to make this boat type float on lava, or false to make it ignore a fluid. Only the
    /// `EntityPart`s attached to the boat's type are asked, for each fluid block the boat's
    /// water scan meets, at the scan's moment (each tick, before it moves); a boat type with no
    /// part costs one table lookup. Server-side, read-only `Host`.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "entity",
        key = "kind",
        host = "read",
        neoforge = "IAbstractBoatExtension.canBoatInFluid"
    )]
    fn can_boat_in_fluid();
}
