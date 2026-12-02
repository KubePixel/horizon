use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IClientItemExtensions.getScopeOverlayTexture`. Client-side.
    pub(in crate::game) fn native_scope_overlay_texture(
        &self,
        call: mod_api::__private::ScopeOverlayTextureCall<'_>,
    ) {
        self.fire_scope_overlay_texture(call);
    }

    /// The GUI atlas sprite the scope draws for the stack being used: vanilla's unless a part of
    /// its item names another the atlas has.
    pub(in crate::game) fn scope_overlay_texture(&self) -> String {
        use crate::game::api_values::TryIntoApi;
        let vanilla = horizon_client::hud_overlays::SPYGLASS_SCOPE;
        let Some(stack) = self
            .using
            .and_then(|(slot, _)| self.stack_in(slot))
            .filter(|s| {
                mod_api::__private::item_listens(mod_api::HookId::ScopeOverlayTexture, &s.item)
            })
        else {
            return vanilla.to_owned();
        };
        let (Ok(api_stack), Ok(mut id)) = (
            stack.try_into_api(),
            mod_api::Identifier::parse(&format!("minecraft:{vanilla}")),
        ) else {
            return vanilla.to_owned();
        };
        self.native_scope_overlay_texture(mod_api::__private::ScopeOverlayTextureCall {
            stack: &api_stack,
            texture: &mut id,
        });
        let answer = id.to_string();
        let sprite = answer.strip_prefix("minecraft:").unwrap_or(&answer);
        if self.gui.atlas.sprites.contains_key(sprite) {
            sprite.to_owned()
        } else {
            vanilla.to_owned()
        }
    }
}
