use super::*;

impl Game<'_> {
    /// `ConnectScreen.startConnecting`: a mod may cancel the attempt. Client-side.
    pub(in crate::game) fn native_client_connecting(
        &mut self,
        address: &str,
        name: &str,
        quick_play: bool,
        canceled: &mut bool,
    ) {
        self.fire_client_connecting(address, name, quick_play, canceled);
    }
}
