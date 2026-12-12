//! Hiding a family of client toasts for one frame.

pub trait Hooks {
    /// Side: client. The toasts of family `kind` are about to draw this frame (Horizon's
    /// per-frame cancel of `ToastManager.extractRenderState`, which mods wrap per toast). It
    /// fires once a frame for each family with a toast on screen, after slots are taken and
    /// timers advanced. Return `Flow::Cancel` to draw none of that family this frame: they keep
    /// their slots, timers and sounds, as under F1. Music's Now Playing toast is `Other`;
    /// download, narrator and chat-safety toasts are `System`. The pause menu's song label and
    /// the title screen's own notices are not toasts and do not ask.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "cancel",
        neoforge = "RenderGuiLayerEvent.Pre",
        cancellable = true
    )]
    fn toast_render_pre();
}
