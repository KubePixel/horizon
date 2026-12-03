//! The `render_features` hook.

pub trait Hooks {
    /// Draw one feature type's submitted features (see `register_feature_renderers`), asked once
    /// per frame for each type with features, after its stage's own geometry. `feature_type` is
    /// the type and every mod is asked about every type, so a mod ignores types it does not own.
    /// `features` are in submission order. `draw` is the view's `WorldDrawContext` and shares its
    /// limits. Client-only, noncancellable.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "RegisterFeatureRenderersEvent (registration only; no per-frame event)",
        cancellable = false
    )]
    fn render_features();
}
