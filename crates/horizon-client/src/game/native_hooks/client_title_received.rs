use super::*;

impl Game<'_> {
    /// The server set the title or, with `subtitle`, the subtitle: mods may
    /// replace `message` or `cancel` it. Client-side.
    pub(in crate::game) fn native_client_title_received(
        &mut self,
        call: mod_api::__private::ClientTitleReceivedCall<'_>,
    ) {
        self.fire_client_title_received(call);
    }
}
