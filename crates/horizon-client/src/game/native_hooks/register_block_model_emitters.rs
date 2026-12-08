use super::*;

impl Game<'_> {
    /// Native quads made while a block meshes (see `register_block_model_emitters`). Asked once
    /// at start, on the client, before resources load.
    pub(in crate::game) fn native_register_block_model_emitters(
        context: &mod_api::RegistrationContext,
        emitters: &mut dyn BlockModelEmitters,
    ) {
        Self::fire_register_block_model_emitters(context, emitters);
    }
}
