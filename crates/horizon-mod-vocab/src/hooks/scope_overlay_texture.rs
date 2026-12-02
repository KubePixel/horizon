//! The `scope_overlay_texture` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IClientItemExtensions.getScopeOverlayTexture`: the texture drawn over the
    /// view while the local player scopes with `stack` in first person (an item scopes while it
    /// is used with the spyglass's use animation, `UseAnimation::Spyglass`). `texture` arrives
    /// with vanilla's, `minecraft:misc/spyglass_scope`; set it to draw another. The texture must
    /// be one the GUI atlas has; an unknown one draws vanilla's. Asked each frame the scope
    /// shows, and only of the `ItemPart`s attached to `stack`'s item. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "item",
        key = "stack",
        neoforge = "IClientItemExtensions.getScopeOverlayTexture"
    )]
    fn scope_overlay_texture(stack: &ItemStack, texture: &mut Identifier);
}
