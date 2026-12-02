use super::*;

impl Game<'_> {
    /// The level's render state is extracted (NeoForge's `ExtractLevelRenderStateEvent`): mods
    /// store their data on `data`.
    pub(in crate::game) fn native_extract_level_render_state(
        &self,
        view: &mod_api::WorldRenderView,
        data: &mut mod_api::RenderData,
    ) {
        self.fire_extract_level_render_state(view, data);
    }
}
