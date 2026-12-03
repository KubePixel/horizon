use super::*;

impl Game<'_> {
    /// Blocks that hide faces of their neighbours, by rule: push a `FaceHidingRule` per block (see
    /// `register_face_hiding`). Asked once at start, on the client, before resources load.
    pub(in crate::game) fn native_register_face_hiding(
        context: &mod_api::RegistrationContext,
        rules: &mut Vec<mod_api::FaceHidingRule>,
    ) {
        Self::fire_register_face_hiding(context, rules);
    }
}
