use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A screen is about to be built or announced (`ScreenEvent.Init.Pre`).
    pub(in crate::game) fn native_screen_init_pre(&self, screen: &ScreenView<'_>) {
        self.fire_screen_init_pre(screen);
    }
}
