use super::*;

impl Game<'_> {
    /// `IClientItemExtensions.getFont`: the font id (`namespace:path`) the parts of `stack`'s
    /// item draw its `context` text in (`item_count`, `tooltip`), none for the default font.
    /// Client-side.
    pub(in crate::game) fn item_font(&self, stack: &ItemStack, context: &str) -> Option<String> {
        use crate::game::api_values::TryIntoApi;
        const DEFAULT: &str = "minecraft:default";
        if !mod_api::__private::item_listens(mod_api::HookId::ItemFont, &stack.item) {
            return None;
        }
        let (Ok(api_stack), Ok(mut font)) =
            (stack.try_into_api(), mod_api::Identifier::parse(DEFAULT))
        else {
            return None;
        };
        self.native_item_font(mod_api::__private::ItemFontCall {
            stack: &api_stack,
            context,
            font: &mut font,
        });
        let font = font.to_string();
        (font != DEFAULT).then_some(font)
    }

    pub(in crate::game) fn native_item_font(&self, call: mod_api::__private::ItemFontCall<'_>) {
        self.fire_item_font(call);
    }
}
