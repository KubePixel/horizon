use super::*;

impl Game<'_> {
    /// An entity's render state is extracted (NeoForge's `RegisterRenderStateModifiersEvent`
    /// modifiers): mods store their data on `data`.
    pub(in crate::game) fn native_extract_entity_render_state(
        &self,
        entity: &mod_api::EntityRenderState,
        data: &mut mod_api::RenderData,
    ) {
        self.fire_extract_entity_render_state(entity, data);
    }
}
