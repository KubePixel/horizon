//! The `render_environment_effect` hook.

pub trait Hooks {
    /// Draw a claimed environment effect (see `register_environment_effect_renderers`), asked
    /// every frame for each effect the current dimension's type claims, as the view is extracted.
    /// `draw` is the view's `WorldDrawContext`; what it takes draws with the weather
    /// (`RenderLevelStage::AfterWeather`). Client-only, noncancellable.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "RegisterCustomEnvironmentEffectRendererEvent",
        cancellable = false
    )]
    fn render_environment_effect();
}
