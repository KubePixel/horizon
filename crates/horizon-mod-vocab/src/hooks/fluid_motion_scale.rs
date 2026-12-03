//! The `fluid_motion_scale` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IEntityExtension.getFluidMotionScale`: the scale of the swimming stroke of
    /// the mob `entity` of type `kind` in `fluid` (`minecraft:water`, or a mod fluid's id).
    /// `scale` arrives as the fluid's own `motion_scale` (water's 0.014); the stroke is scaled by
    /// `scale` over 0.014. A negative or non-finite answer is ignored. Only the `EntityPart`s
    /// attached to the mob's type are asked, once a tick while it is in a fluid; an entity type
    /// with no part costs one table lookup. Mobs only. Server-side, read-only `Host`.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "entity",
        key = "kind",
        host = "read",
        neoforge = "IEntityExtension.getFluidMotionScale"
    )]
    fn fluid_motion_scale();
}
