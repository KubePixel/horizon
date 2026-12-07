use super::*;

impl Game<'_> {
    /// The connection to a server reached `phase`. Client-side.
    pub(in crate::game) fn native_client_connection_phase(
        &mut self,
        phase: mod_api::ClientConnectionPhase,
    ) {
        self.fire_client_connection_phase(phase);
    }
}
