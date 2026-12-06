use super::*;

impl Game<'_> {
    /// `MouseHandler.accumulatedDX/DY` before the view turns by them: `cancel` swallows the
    /// movement. Client-side.
    pub(in crate::game) fn native_mouse_look_delta(&self, dx: f64, dy: f64, cancel: &mut bool) {
        self.fire_mouse_look_delta(dx, dy, cancel);
    }
}
