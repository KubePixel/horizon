//! The `living_fluid_vertical` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A living entity is about to rise in water or lava because it jumps (`jumpInFluid`), or the
    /// player to sink because it sneaks (`sinkInFluid`). `fluid` is `minecraft:water` or
    /// `minecraft:lava`, `sinking` says which, and `speed` is what the tick adds to its vertical
    /// velocity: vanilla's 0.04 for the player and a floating mob, 0.3 for a mob that does not
    /// float, 0.01 for a bee, -0.04 for a sneaking player. A mod may change it, to 0 to hold the
    /// entity still. A magma cube's lava hop sets its velocity outright and is not asked. Fires on
    /// both sides, on the client's replayed ticks too, with the loop `context` of the side that
    /// ticks the entity: register the mod on both, and keep the listener a pure function of its
    /// inputs so prediction and the server agree.
    #[notes = r#"## Rising and sinking in fluids

- **`living_fluid_vertical(context, entity, kind, fluid, sinking, speed)`**: edit the vertical speed a tick adds where a living entity jumps in water or lava (`LivingEntity.jumpInLiquid`, NeoForge's `IEntityExtension.jumpInFluid`) or the player sneaks in it (`LocalPlayer.goDownInWater`, `sinkInFluid`). `speed` starts at vanilla's: 0.04 for the player and floating mobs, 0.3 for mobs that don't float, 0.01 for bees, -0.04 for the sneaking player. It is a global hook keyed by the entity's `kind`, not an entity method. A magma cube's lava hop (it sets its velocity) is not asked. Both sides, replayed ticks too; keep the listener pure. With no listener the cost is one `listened` branch per call. Diverges from upstream: a global hook in place of the per-entity methods."#]
    #[hook(
        side = "both",
        contract = "listen",
        context = "loop",
        cancellable = false,
        target = "horizon_client_lib::motion::native_living_fluid_vertical",
        neoforge = "IEntityExtension.jumpInFluid, IEntityExtension.sinkInFluid"
    )]
    fn living_fluid_vertical();
}
