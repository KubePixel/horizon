//! The `menu_button_clicked` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A player pressed button `id` of the mod menu type `menu` they have open as window `window`
    /// (`AbstractContainerMenu.clickMenuButton`, sent by `MenuRef::click_button`), on the server.
    /// This is the button route of a menu with no block behind it: one `PlayerRef::open_mod_menu`
    /// opened, with container slots or none. A block's menu keeps `menu_button`. The server has
    /// already checked what `handleContainerButtonClick` checks: `window` is the player's open
    /// menu, they are not a spectator, and the menu is still valid. A part writes the menu's
    /// data slots (`menu_set_data`) or opens another menu in answer. No player state is swapped
    /// in: the menu helpers take the player's UUID.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "menu",
        key = "menu",
        neoforge = "none (vanilla AbstractContainerMenu.clickMenuButton; NeoForge adds no event)"
    )]
    fn menu_button_clicked();
}
