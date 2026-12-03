use super::*;

impl Game<'_> {
    /// Collect the mods' environment effect claims once at startup.
    pub(in crate::game) fn native_register_environment_effect_renderers(
        context: &mod_api::RegistrationContext,
        claims: &mut Vec<mod_api::EnvironmentEffectClaim>,
    ) {
        Self::fire_register_environment_effect_renderers(context, claims);
    }
}
