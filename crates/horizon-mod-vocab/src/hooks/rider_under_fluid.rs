//! The `rider_under_fluid` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IEntityExtension.canBeRiddenUnderFluidType`: may `rider`, a passenger of the
    /// entity `vehicle` of type `kind`, stay on it with its eyes in `fluid` (always
    /// `minecraft:water`, the one fluid 26.3 checks)? `stays` arrives as vanilla's answer: false
    /// for a mount type in the `minecraft:dismounts_underwater` tag. Set it true to keep the
    /// rider on, or false to throw it off. Only the `EntityPart`s attached to the vehicle's
    /// type are asked, each tick the rider's eyes are in water; an entity type with no part
    /// costs one table lookup.
    #[hook(
        side = "both",
        contract = "listen",
        scope = "entity",
        key = "kind",
        host = "read",
        neoforge = "IEntityExtension.canBeRiddenUnderFluidType"
    )]
    fn rider_under_fluid();
}
