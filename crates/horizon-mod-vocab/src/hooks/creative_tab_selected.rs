//! The `creative_tab_selected` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The creative screen switched tab (`CreativeModeInventoryScreen.selectTab`, at HEAD: after
    /// a click on a tab, the chat key's jump to the search tab, a controller's tab switch,
    /// `ClientHost::creative_select_tab`). `tab` is the new tab's id and `previous` the one the
    /// screen had before, None when it had none. Not fired for a page flip, for a re-select of the
    /// tab already shown, or for the tab the screen opens on.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "none (CreativeModeInventoryScreen.selectTab fires no event)",
        cancellable = false
    )]
    fn creative_tab_selected();
}
