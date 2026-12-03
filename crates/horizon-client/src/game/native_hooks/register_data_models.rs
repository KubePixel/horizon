use super::*;

impl Game<'_> {
    /// Blocks whose model is picked from their position's model data: push a `DataModel` per
    /// block (see `register_data_models`). Asked once at start, on the client, before resources
    /// load.
    pub(in crate::game) fn native_register_data_models(
        context: &mod_api::RegistrationContext,
        models: &mut Vec<mod_api::DataModel>,
    ) {
        Self::fire_register_data_models(context, models);
    }
}
