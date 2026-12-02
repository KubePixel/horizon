use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IItemExtension.getSweepHitBox`: the box a sweep of weapon `stack` hits around the
    /// target box `target_min..target_max`. `hit_min..hit_max` arrive with vanilla's box; the
    /// parts of the stack's item may set it.
    #[inline(never)]
    pub(in crate::game) fn native_sweep_hit_box(
        &self,
        call: mod_api::__private::SweepHitBoxCall<'_>,
    ) {
        self.fire_sweep_hit_box(call);
    }

    /// `native_sweep_hit_box` with the attacker (the acting player) and the struck entity's id.
    pub(in crate::game) fn sweep_hit_box_asked(
        &self,
        stack: &ItemStack,
        target_box: ([f64; 3], [f64; 3]),
        hit: (&mut [f64; 3], &mut [f64; 3]),
        target_id: Option<u32>,
    ) {
        let target = target_id
            .and_then(|id| Some(EntityRef::new(self.native_lifecycle.epoch()?, id)));
        if !mod_api::__private::item_listens(mod_api::HookId::SweepHitBox, &stack.item) {
            return;
        }
        let Ok(api_stack) = stack.try_into_api() else {
            return;
        };
        let player = self.effect_living_ref(None);
        self.native_sweep_hit_box(mod_api::__private::SweepHitBoxCall {
            stack: &api_stack,
            target_min: target_box.0,
            target_max: target_box.1,
            hit_min: hit.0,
            hit_max: hit.1,
            player,
            target,
        });
    }
}
