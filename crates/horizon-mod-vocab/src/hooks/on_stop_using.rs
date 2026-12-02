//! An item's use ends.
pub trait Hooks {
    /// NeoForge's `IItemExtension.onStopUsing`: the use of `stack` is over, whatever ended it: a
    /// release, the use finishing, a switch to another slot or item, a stop command (the player's
    /// `LivingEntity.stopUsingItem`). `entity` is the user and `time_left` the use ticks still to
    /// run (`useItemRemaining`; 0 when none was recorded). Told after the vanilla release and
    /// `release_using` ran, before the use state clears. Only the `ItemPart`s attached to
    /// `stack`'s item are told, on both sides; a mob's use does not tell yet.
    #[hook(
        side = "both",
        contract = "listen",
        scope = "item",
        key = "stack",
        host = "read",
        neoforge = "IItemExtension.onStopUsing"
    )]
    fn on_stop_using(stack: &ItemStack, entity: Option<LivingRef>, time_left: i32);
}
