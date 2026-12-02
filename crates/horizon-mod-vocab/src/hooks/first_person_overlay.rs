//! The `first_person_overlay` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IClientItemExtensions.renderFirstPersonOverlay`: the local player sees
    /// through their own eyes wearing or holding `stack` in `slot` (`head`, `chest`, `legs`,
    /// `feet`, `mainhand` or `offhand`, vanilla's `EquipmentSlot` names); draw what it shows
    /// over the view (a visor, a mask) with the drawing context. Asked each frame the HUD shows
    /// in first person, where the camera overlays draw (a carved pumpkin's blur), in that slot
    /// order, and only of the `ItemPart`s attached to `stack`'s item. Not asked while the player
    /// looks through a spyglass. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "item",
        key = "stack",
        neoforge = "IClientItemExtensions.renderFirstPersonOverlay"
    )]
    fn first_person_overlay(draw: &mut dyn DrawContext, stack: &ItemStack, slot: &str);
}
