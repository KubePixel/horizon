use super::*;

impl Game<'_> {
    /// NeoForge's `ClientStartedEvent`: once per process, after setup and the client configs.
    pub(in crate::game) fn native_client_started(&mut self) {
        if self.options.is_client_start() {
            self.fire_client_started();
        }
    }
}
