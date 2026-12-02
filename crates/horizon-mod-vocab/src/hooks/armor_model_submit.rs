//! The `armor_model_submit` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IClientItemExtensions.getHumanoidArmorModel`, `getGenericArmorModel` and
    /// `setupModelAnimations`: a worn armour piece `stack` that a mod draws with a model of its
    /// own. Once a frame for each mob and player in view wearing `stack` in `slot` (`Head`,
    /// `Chest`, `Legs` or `Feet`), right after the mods' entity layers, only of the `ItemPart`s
    /// attached to `stack`'s item. An item with such a part has no equipment-asset layer drawn
    /// in this build: no base, trim or glint, wherever armour is drawn from worn stacks (the
    /// screens' previews of the player show no armour for it); the part draws all of it.
    /// `entity` is the wearer's render state, as `render_living_post` has it; `draw` is posed at
    /// its feet, turned with its body, and what it draws is kept; `parts` are a humanoid model's
    /// parts as vanilla posed them this frame, the setup `setupModelAnimations` does: attach
    /// geometry to an arm, the head or a leg without animating it again. None for a model that
    /// isn't humanoid. Not drawn for a wearer whose `render_living_pre` a mod canceled. The
    /// model is the mod's own geometry through `draw`; vanilla's model classes are not exposed.
    /// Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "item",
        key = "stack",
        neoforge = "IClientItemExtensions.getHumanoidArmorModel, IClientItemExtensions.getGenericArmorModel, IClientItemExtensions.setupModelAnimations"
    )]
    fn armor_model_submit();
}
