//! The `entity_can_swim_in_fluid` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `ILivingEntityExtension.canSwimInFluidType`: may the player `entity` of type
    /// `kind` swim in `fluid` (a fluid key, source or flowing form)? `can_swim` arrives as the
    /// answer so far: water, or a mod fluid declaring `can_swim`, then the global `can_swim_in_fluid`
    /// listeners'. `fire_resistance` is the player's active Fire Resistance effect. Only the
    /// `EntityPart`s attached to the player type (`minecraft:player`) are asked, in the movement
    /// loop that tests the fluid; with no part the cost is one table lookup. A mob's answer is
    /// `can_start_swimming`, asked of its type once a tick. It fires on both sides and on the
    /// client's replayed ticks, with the loop `context` and no `Host`: keep the part pure.
    #[hook(
        side = "both",
        contract = "listen",
        context = "loop",
        scope = "entity",
        key = "kind",
        cancellable = false,
        target = "horizon_client_lib::motion::native_entity_can_swim_in_fluid",
        neoforge = "ILivingEntityExtension.canSwimInFluidType"
    )]
    fn entity_can_swim_in_fluid();
}
