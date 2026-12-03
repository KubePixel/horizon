use super::*;

impl Game<'_> {
    /// The typed properties a mod's block entities put in their model data (NeoForge's
    /// `ModelProperty`): push a `ModelProperty` each, its id `<mod id>:<path>`. Asked once at
    /// start, on the client, before resources load.
    pub(in crate::game) fn native_register_model_properties(
        context: &mod_api::RegistrationContext,
        properties: &mut Vec<mod_api::ModelProperty>,
    ) {
        Self::fire_register_model_properties(context, properties);
    }
}
