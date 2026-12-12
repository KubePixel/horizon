//! The `gui_layer_pre` hook: declarations the mod API generator reads (see `hooks/mod.rs`).
// catalog-order: 0144

pub trait Hooks {
    /// Before one of vanilla's HUD layers is drawn (`RenderGuiLayerEvent.Pre`):
    /// draw here to put something below the layer, or set `canceled` to hide
    /// it. `layer` is the layer's id, in the order Horizon draws them:
    /// `minecraft:crosshair`, `hotbar`, `effects`, `boss_overlay`,
    /// `vehicle_health` (only riding a mount), `contextual_info_bar` (the
    /// mount's jump bar, the locator bar or the experience bar, with the level
    /// number), `player_health` (the health, armor, food and air rows, drawn in
    /// one pass), `selected_item_name` or, for a spectator, `spectator_tooltip`
    /// (the spectator menu's prompt or selected entry), `sleep_overlay`,
    /// `overlay_message` (the action bar), `title`, `scoreboard_sidebar`,
    /// `subtitle_overlay`, `chat` and `tab_list`. A layer F1 hides fires nothing, and the chat
    /// screen draws the focused chat itself, so `chat` is only the unfocused
    /// lines. Before them all, `minecraft:camera_overlays` (`Hud.extractCameraOverlays`: the
    /// vignette, spyglass scope, pumpkin and other worn overlays, powder snow, portal and
    /// nausea); after the screen and the toasts, while F3 shows something,
    /// `minecraft:debug_overlay`. A mod layer cannot be placed relative to those two. Draw with `native_fill`, `native_text`
    /// and the sprite helpers; `draw.size()` is the GUI
    /// size. A layer a mod registered (`register_gui_layers`) fires this
    /// and `gui_layer_post` too, with its own id, in its place among
    /// these.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "canceled",
        neoforge = "RenderGuiLayerEvent.Pre",
        cancellable = true
    )]
    fn gui_layer_pre();
}
