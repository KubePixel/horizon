//! Client feature renderer registration.

pub trait Hooks {
    /// Register feature renderers, once at client startup (NeoForge 26.3's
    /// `RegisterFeatureRenderersEvent`): push a [`FeatureRenderer`] into `event.renderers` for
    /// each feature type the mod owns. Any renderer, layer or drawing part of any mod then
    /// submits that type with `ClientHost::submit_feature`, and `Hooks::render_features` draws them.
    #[notes = r#"## Feature renderers

`Hooks::register_feature_renderers` is the counterpart of NeoForge 26.3's
`RegisterFeatureRenderersEvent`. 26.x renderers submit typed draw requests (features) and a
registered renderer draws each type. Horizon's route:

1. A mod registers `FeatureRenderer::new("mymod:pipe_cap", RenderLevelStage::AfterOpaqueFeatures, 0)`.
   The type must be `namespace:path` outside `minecraft`; an invalid or repeated type is logged
   and dropped (the first registration wins).
2. Anything that runs on the client (an entity renderer, an entity layer, a block entity drawing
   part, `submit_custom_geometry`) calls `ClientHost::submit_feature(type, &RenderFeature)` with a
   world origin, a 3x4 transform and a byte payload. A type nobody registered is refused with
   `FeatureError::UnknownType`; the limits are `RenderFeature::MAX_DATA` and `MAX_PER_FRAME`.
3. Each frame, per type with features, in (stage, order) order, `Hooks::render_features` is
   asked once with all that type's features in submission order and the view's
   `WorldDrawContext`; what it draws appears after the stage's own geometry. Every mod is asked
   about every type: ignore types you do not own. Features clear every frame.

With no renderer registered, a frame costs one atomic load."#]
    #[hook(
        side = "client",
        contract = "collect",
        out = "renderers",
        context = "registration",
        neoforge = "RegisterFeatureRenderersEvent"
    )]
    fn register_feature_renderers();
}
