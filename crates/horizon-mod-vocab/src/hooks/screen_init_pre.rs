//! The `screen_init_pre` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A screen is about to be built: opening, or (for an overlay or a resize the frame
    /// observes) about to be announced by `screen_init_post`, which follows it
    /// (`ScreenEvent.Init.Pre`). It only hears: a screen's widgets can't be skipped.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "ScreenEvent.Init.Pre",
        cancellable = false,
        fabric = "ScreenEvents.BEFORE_INIT",
    )]
    fn screen_init_pre();
}
