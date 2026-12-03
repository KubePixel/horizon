use super::*;

impl Game<'_> {
    /// `IItemExtension.onDestroyed`: the dropped item entity `entity` holding `stack` was destroyed
    /// by damage of type `source`, still in the level. Server-side.
    #[inline(never)]
    pub(in crate::game) fn native_item_destroyed(
        &mut self,
        call: mod_api::__private::ItemDestroyedCall<'_>,
    ) {
        self.fire_item_destroyed(call);
    }

    /// Tells the parts of `stack`'s item that item entity `entity` was destroyed by `source`; a
    /// stack no part is attached to is not converted.
    pub(in crate::game) fn item_destroyed_by(
        &mut self,
        stack: &ItemStack,
        source: &str,
        entity: u32,
    ) {
        if !mod_api::__private::item_listens(mod_api::HookId::ItemDestroyed, &stack.item) {
            return;
        }
        let Ok(stack) = stack.try_into_api() else {
            return;
        };
        self.native_item_destroyed(mod_api::__private::ItemDestroyedCall {
            stack: &stack,
            source,
            entity,
        });
    }
}
