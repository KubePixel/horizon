//! The `entity_can_drown_in_fluid` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `ILivingEntityExtension.canDrownInFluidType`: does the entity `entity` of type
    /// `kind`, with its eyes in `fluid` (`minecraft:water`, or a mod fluid's key), drown in it?
    /// `can_drown` arrives as the fluid's answer: true for water, and for a mod fluid declaring
    /// `can_drown`. Set it false to let the type breathe there, or true to make it drown in a fluid
    /// that does not drown. The air supply's other rules (bubble columns, Water Breathing, the
    /// nautilus' breath, `living_breathe`) still apply after it. Asked of the player and of the
    /// mobs with the generic air logic, once per tick for each fluid at their eyes; a water
    /// animal, axolotl or nautilus has its own air logic and is not asked. Only the `EntityPart`s
    /// attached to the entity's type are asked; an entity type with no part costs one table
    /// lookup. Both sides; the loop `context`, no `Host`; keep the part pure.
    #[hook(
        side = "both",
        contract = "listen",
        context = "loop",
        scope = "entity",
        key = "kind",
        cancellable = false,
        target = "horizon_client_lib::breathing::native_entity_can_drown_in_fluid",
        neoforge = "ILivingEntityExtension.canDrownInFluidType"
    )]
    fn entity_can_drown_in_fluid();
}
