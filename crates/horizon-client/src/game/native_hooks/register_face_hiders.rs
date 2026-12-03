use super::*;

impl Game<'_> {
    /// Native face hiders for blocks (see `register_face_hiders`). Asked once at start, on the
    /// client, before resources load.
    pub(in crate::game) fn native_register_face_hiders(
        context: &mod_api::RegistrationContext,
        hiders: &mut dyn FaceHiders,
    ) {
        Self::fire_register_face_hiders(context, hiders);
    }
}
