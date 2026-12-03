use super::*;

impl Game<'_> {
    /// Collect the mods' picture-in-picture element types once at startup.
    pub(in crate::game) fn native_register_picture_in_picture_renderers(
        context: &mod_api::RegistrationContext,
        elements: &mut Vec<String>,
    ) {
        Self::fire_register_picture_in_picture_renderers(context, elements);
    }
}
