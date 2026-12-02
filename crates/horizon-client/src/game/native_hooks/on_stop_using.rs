use super::*;

impl Game<'_> {
    /// `IItemExtension.onStopUsing`: the use of `stack` ended with `time_left` ticks to run.
    #[inline(never)]
    pub(in crate::game) fn native_on_stop_using(
        &self,
        call: mod_api::__private::OnStopUsingCall<'_>,
    ) {
        self.fire_on_stop_using(call);
    }

    /// Tells the parts of `stack`'s item the player's use of it ended; a stack no part is attached
    /// to is not converted.
    pub(in crate::game) fn tell_stop_using(&self, stack: &ItemStack, time_left: i32) {
        if !mod_api::__private::item_listens(mod_api::HookId::OnStopUsing, &stack.item) {
            return;
        }
        let Ok(api_stack) = stack.try_into_api() else {
            return;
        };
        let entity = self.effect_living_ref(None);
        self.native_on_stop_using(mod_api::__private::OnStopUsingCall {
            stack: &api_stack,
            entity,
            time_left,
        });
    }
}
