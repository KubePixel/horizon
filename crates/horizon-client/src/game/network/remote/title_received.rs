//! The server's titles told to mods (`client_title_received`, `client_titles_cleared`).
use super::Game;

impl Game<'_> {
    /// A title or, with `subtitle`, a subtitle from the server: mods may
    /// replace it or cancel it. `None` when cancelled.
    pub(super) fn title_received(
        &mut self,
        subtitle: bool,
        line: horizon_client::text::Text,
    ) -> Option<horizon_client::text::Text> {
        if !mod_api::__private::listened(mod_api::HookId::ClientTitleReceived) {
            return Some(line);
        }
        // A line the API's text form cannot hold is not told, as chat's.
        let Ok(mut message) = horizon_client_lib::api_text::to_api(&line) else {
            return Some(line);
        };
        let mut cancel = false;
        self.native_client_title_received(mod_api::__private::ClientTitleReceivedCall {
            subtitle,
            message: &mut message,
            cancel: &mut cancel,
        });
        if cancel {
            use mod_api::ClientMessageCanceled as Kind;
            let kind = if subtitle { Kind::Subtitle } else { Kind::Title };
            self.message_canceled(kind, &message);
            return None;
        }
        Some(horizon_client_lib::api_text::to_engine(&message).unwrap_or(line))
    }

    /// `handleTitlesClear`, after the titles are gone.
    pub(super) fn titles_cleared(&mut self, reset: bool) {
        if mod_api::__private::listened(mod_api::HookId::ClientTitlesCleared) {
            self.native_client_titles_cleared(reset);
        }
    }
}
