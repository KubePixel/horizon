//! A held item's own first-person pose.
pub trait Hooks {
    /// NeoForge's `IClientItemExtensions.applyForgeHandTransform`: asked as one first-person
    /// hand holding `stack` is posed, only of the `ItemPart`s attached to `stack`'s item (maps
    /// and the empty arm are not asked; use `render_hand` for those). `render` is the hand as
    /// `render_hand` gives it: `render.hand`, `swing`, `equip`; add to `translation`,
    /// `rotation` (pitch, yaw, roll in degrees) and `scale` as `render_hand` does, in the hands'
    /// view space under the hand sway. Set `replace_vanilla` to skip vanilla's own pose for the
    /// item (its equip lift, swing and use animation), as NeoForge's `true` does: the item is
    /// then placed by this transform alone. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "item",
        key = "stack",
        neoforge = "IClientItemExtensions.applyForgeHandTransform"
    )]
    fn apply_hand_transform();
}
