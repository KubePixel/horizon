//! The `menu_client_open` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The client opens mod menu type `menu` as window `window`
    /// (`IMenuTypeExtension.create(windowId, inventory, data)`): `data` is the extra bytes
    /// the server gave when it opened the menu (`player_open_mod_menu`'s `extra`, or
    /// `menu_extra_data`'s), empty when it gave none, and `pos` the block it is of, when
    /// any. This is where NeoForge's client factory reads the buffer: keep what the screen
    /// needs and lay it out in `menu_screen` or the block's `screen`. Asked once for each
    /// open, before the screen's layout is asked; the engine still builds the menu itself.
    /// Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        scope = "menu",
        key = "menu",
        neoforge = "IMenuTypeExtension.create"
    )]
    fn menu_client_open();
}
