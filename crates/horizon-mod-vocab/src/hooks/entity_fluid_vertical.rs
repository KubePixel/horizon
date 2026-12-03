//! The `entity_fluid_vertical` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IEntityExtension.jumpInFluid` and `sinkInFluid`: the entity `entity` of type
    /// `kind` is about to rise in `fluid` (`minecraft:water` or `minecraft:lava`) because it jumps
    /// (`sinking` false), or the player to sink because it sneaks (`sinking` true). `speed` arrives
    /// as what the tick adds to its vertical velocity (the global `living_fluid_vertical` hook's
    /// listeners have already had their say): vanilla's 0.04 for the player and a floating mob, 0.3
    /// for a mob that does not float, 0.01 for a bee, -0.04 for a sneaking player. Set it to change
    /// this entity type's step, to 0 to hold it still. A magma cube's lava hop sets its velocity
    /// outright and is not asked. Only the `EntityPart`s attached to the entity's type are asked;
    /// an entity type with no part costs one table lookup. It fires on both sides, on the client's
    /// replayed ticks too, with the loop `context` of the side that ticks the entity and no `Host`:
    /// register the mod on both and keep the part a pure function of its inputs.
    #[hook(
        side = "both",
        contract = "listen",
        context = "loop",
        scope = "entity",
        key = "kind",
        cancellable = false,
        target = "horizon_client_lib::motion::native_entity_fluid_vertical",
        neoforge = "IEntityExtension.jumpInFluid, IEntityExtension.sinkInFluid"
    )]
    fn entity_fluid_vertical();
}
