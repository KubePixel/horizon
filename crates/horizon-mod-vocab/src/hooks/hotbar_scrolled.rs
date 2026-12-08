//! The `hotbar_scrolled` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The mouse wheel or a controller bumper moved the local player's selected hotbar slot from
    /// `old_slot` to `new_slot` (0 to 8; Fabric's `ClientHotbarScrollEvents.AFTER`), after
    /// `mouse_scrolling` let it through. Not told for a spectator's menu or flying speed, nor
    /// while a replay plays. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "none (NeoForge has no such event)",
        fabric = "ClientHotbarScrollEvents.AFTER"
    )]
    fn hotbar_scrolled();
}
