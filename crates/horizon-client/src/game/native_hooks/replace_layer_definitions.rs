use super::*;

impl Game<'_> {
    /// Vanilla entity model layers mods build anew (`EntityModelSet.vanilla`): push each one's
    /// vanilla id (`minecraft:zombie#main`) and the `LayerDefinition` that takes its place in the
    /// model set. Asked once at start, on the client.
    pub(in crate::game) fn native_replace_layer_definitions(
        context: &mod_api::RegistrationContext,
        layers: &mut Vec<(String, LayerDefinition)>,
    ) {
        Self::fire_replace_layer_definitions(context, layers);
    }
}
