//! Feature types a client mod draws itself (`Hooks::register_feature_renderers`,
//! `ClientHost::submit_feature`, `Hooks::render_features`).
use crate::client::world_draw::RenderLevelStage;

/// A feature type a mod owns, and where in the world pass its features draw.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct FeatureRenderer {
    /// `<namespace>:<path>` in a namespace other than vanilla's, like `mymod:pipe_cap`.
    pub feature_type: String,
    /// The stage after which its features draw.
    pub stage: RenderLevelStage,
    /// Among renderers of one stage, lower draws first; ties keep registration order.
    pub order: i32,
}
impl FeatureRenderer {
    /// Draw `feature_type` after `stage`, at `order`.
    pub fn new(feature_type: impl Into<String>, stage: RenderLevelStage, order: i32) -> Self {
        Self {
            feature_type: feature_type.into(),
            stage,
            order,
        }
    }
}

/// One submitted feature: any renderer, layer or drawing part sends one with
/// `ClientHost::submit_feature`, and the registered renderer draws it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct RenderFeature {
    /// World-space origin, like `ModelInstance::origin`.
    pub origin: [f64; 3],
    /// Row-major 3x4 transform local to `origin`.
    pub transform: [f32; 12],
    /// The renderer's own payload (at most [`RenderFeature::MAX_DATA`] bytes).
    pub data: Vec<u8>,
}
impl RenderFeature {
    /// The most payload bytes one feature carries.
    pub const MAX_DATA: usize = 65_536;
    /// The most features one frame holds.
    pub const MAX_PER_FRAME: usize = 4_096;
    /// A feature at `origin` with the identity transform.
    pub fn new(origin: [f64; 3], data: Vec<u8>) -> Self {
        Self {
            origin,
            transform: [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0.],
            data,
        }
    }
}

/// Why a feature was refused. The frame's other features are unaffected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub enum FeatureError {
    /// No mod registered a renderer for this feature type.
    UnknownType,
    /// The origin or transform is not finite.
    NonFinite,
    /// The payload exceeds `RenderFeature::MAX_DATA`.
    TooLarge,
    /// The frame already holds `RenderFeature::MAX_PER_FRAME` features.
    TooMany,
}
