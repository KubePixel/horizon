//! Whether a use goes on across a changed stack.
pub trait Hooks {
    /// NeoForge's `IItemExtension.canContinueUsing`: every tick of a use, the stack now in the
    /// using hand (`stack`) is compared with the stack the use began with (`other`)
    /// (`LivingEntity.updatingUsingItem`). `can_continue` arrives with vanilla's answer, whether
    /// both are the same item; a part sets it `true` to keep the use going across another item
    /// or an item whose data changed, or `false` to end it. Asked of the parts attached to
    /// `stack`'s item, for the player's use, on both sides; a mob's use keeps vanilla's test.
    /// An item with no such part costs one table lookup.
    #[hook(
        side = "both",
        contract = "listen",
        scope = "item",
        key = "stack",
        host = "read",
        neoforge = "IItemExtension.canContinueUsing"
    )]
    fn can_continue_using(stack: &ItemStack, other: &ItemStack, can_continue: &mut bool);
}
