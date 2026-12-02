use super::*;

impl Game<'_> {
    /// `IItemExtension.canContinueUsing`: may the use that began with `other` go on with `stack`
    /// in the hand? `can_continue` arrives with vanilla's `isSameItem`.
    #[inline(never)]
    pub(in crate::game) fn native_can_continue_using(
        &self,
        call: mod_api::__private::CanContinueUsingCall<'_>,
    ) {
        self.fire_can_continue_using(call);
    }

    /// The use-continues answer for the held `stack` against the stack the use began with: the
    /// item test, then the parts of `stack`'s item. A stack no part is attached to is not converted.
    pub(in crate::game) fn can_continue_using(&self, stack: &ItemStack, began: &ItemStack) -> bool {
        let mut can_continue = stack.item == began.item;
        if !mod_api::__private::item_listens(mod_api::HookId::CanContinueUsing, &stack.item) {
            return can_continue;
        }
        let (Ok(api_stack), Ok(api_began)) = (stack.try_into_api(), began.try_into_api()) else {
            return can_continue;
        };
        self.native_can_continue_using(mod_api::__private::CanContinueUsingCall {
            stack: &api_stack,
            other: &api_began,
            can_continue: &mut can_continue,
        });
        can_continue
    }
}
