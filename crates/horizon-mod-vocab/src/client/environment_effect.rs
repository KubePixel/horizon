//! The environment effects a client mod can draw for a dimension in place of vanilla's
//! (`Hooks::register_environment_effect_renderers`, `Hooks::render_environment_effect`).
use crate::Identifier;

/// One of the environment effects vanilla draws around a world view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub enum EnvironmentEffect {
    /// The rain and snow columns around the camera.
    Precipitation,
    /// The cloud layer.
    Clouds,
}

/// A mod's claim on one effect of a dimension: vanilla stops drawing `effect` there and the mod's
/// `Hooks::render_environment_effect` draws it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct EnvironmentEffectClaim {
    /// The dimension type's id (`minecraft:overworld`).
    pub dimension_type: Identifier,
    /// The effect the mod draws there.
    pub effect: EnvironmentEffect,
}
impl EnvironmentEffectClaim {
    /// Claim `effect` for the dimension type `dimension_type`.
    pub fn new(dimension_type: Identifier, effect: EnvironmentEffect) -> Self {
        Self {
            dimension_type,
            effect,
        }
    }
}
