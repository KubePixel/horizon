use super::*;

impl Game<'_> {
    /// `ServerStatusPinger`'s `handleStatusResponse`: the status `address` answered with.
    /// Client-side.
    pub(in crate::game) fn native_server_status_received(
        &self,
        address: &str,
        status: &mod_api::ServerListStatus,
    ) {
        self.fire_server_status_received(address, status);
    }
}
