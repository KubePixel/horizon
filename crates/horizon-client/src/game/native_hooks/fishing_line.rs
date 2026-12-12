use super::*;

impl Game<'_> {
    /// A fishing hook's line is about to be drawn between `hook_end` and `hand_end`
    /// (`FishingHookRenderer.submit`); set `cancel` and it is not, `hide_bobber` and neither is the
    /// bobber. Client-side.
    pub(in crate::game) fn native_fishing_line(
        &self,
        call: mod_api::__private::FishingLineCall<'_>,
    ) {
        self.fire_fishing_line(call);
    }
}
