//! The `can_walk_on_powdered_snow` hook: declarations the mod API generator reads (see
//! `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IItemExtension.canWalkOnPowderedSnow`: do boots `stack`, worn on a player's
    /// feet, let them stand on powder snow instead of sinking (`PowderSnowBlock.canEntityWalkOnPowderSnow`)?
    /// `walks` arrives with vanilla's answer: true for leather boots only. Set it either way. Asked
    /// for players, on both sides, wherever their movement reads the feet slot, so the client's
    /// prediction agrees with the server. Only the `ItemPart`s attached to `stack`'s item are
    /// asked; answer from the stack alone, and fast: it is asked every movement tick. An item with
    /// no such part costs one table lookup. Mobs and armor stands still read vanilla's answer.
    #[hook(
        side = "both",
        contract = "listen",
        scope = "item",
        key = "stack",
        host = "read",
        neoforge = "IItemExtension.canWalkOnPowderedSnow"
    )]
    fn can_walk_on_powdered_snow();
}
