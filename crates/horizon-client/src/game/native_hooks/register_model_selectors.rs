use super::*;

impl Game<'_> {
    /// Native selectors that pick a block's models from its position's model data (see
    /// `register_model_selectors`). Asked once at start, on the client, before resources load.
    pub(in crate::game) fn native_register_model_selectors(
        context: &mod_api::RegistrationContext,
        selectors: &mut dyn ModelSelectors,
    ) {
        Self::fire_register_model_selectors(context, selectors);
    }
}
