//! The connection's login and configuration phases told to mods (`client_connection_phase`).
use super::Game;
use horizon_client::net::Reached;
use mod_api::ClientConnectionPhase as Phase;

impl Game<'_> {
    pub(super) fn connection_phase(&mut self, phase: Phase) {
        if mod_api::__private::listened(mod_api::HookId::ClientConnectionPhase) {
            self.native_client_connection_phase(phase);
        }
    }

    /// A connection ended: told as the login's or a configuration's end when it ended there;
    /// an end in play is `client_player_logging_out`'s.
    pub(super) fn connection_ended_phase(&mut self) {
        let Some(r) = self.remote.as_ref() else {
            return;
        };
        let phase = match r.session.reached() {
            Reached::Connecting => return,
            Reached::Login => Phase::LoginDisconnect,
            Reached::LoggedIn if !r.joined || r.reconfiguring.is_some() => {
                Phase::ConfigurationDisconnect
            }
            Reached::LoggedIn => return,
        };
        self.connection_phase(phase);
    }
}
