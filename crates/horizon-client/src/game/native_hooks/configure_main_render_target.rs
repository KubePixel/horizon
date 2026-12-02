use super::*;

impl Game<'_> {
    /// Collect the mods' main render target requests once at startup.
    pub(in crate::game) fn native_configure_main_render_target(
        context: &mod_api::RegistrationContext,
        requests: &mut Vec<mod_api::MainTargetRequest>,
    ) {
        Self::fire_configure_main_render_target(context, requests);
    }
}
