use super::*;

impl Game<'_> {
    /// Collect the mods' feature renderers once at startup.
    pub(in crate::game) fn native_register_feature_renderers(
        context: &mod_api::RegistrationContext,
        renderers: &mut Vec<mod_api::FeatureRenderer>,
    ) {
        Self::fire_register_feature_renderers(context, renderers);
    }
}
