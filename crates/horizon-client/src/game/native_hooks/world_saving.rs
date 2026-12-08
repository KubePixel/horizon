use super::*;

impl Game<'_> {
    /// The server is about to save the whole world. `wait` says chunk writes will be flushed
    /// before the save returns.
    pub(in crate::game) fn native_world_saving(&mut self, wait: bool) {
        self.fire_world_saving(wait);
    }
}
